//! Chiffrement en enveloppe par dossier (ADR-0005).
//!
//! - La **KEK** (clé maîtresse, 256 bits) est lue dans un fichier monté par le
//!   déploiement (`LIBRE_PAIE_KEK_FILE`, cf. `deploy/terraform`) : 64 chiffres
//!   hexadécimaux, suivis au plus d'un saut de ligne.
//! - Chaque dossier a une **DEK** (256 bits, aléa du système), stockée enveloppée
//!   par la KEK dans `cle_dossier`.
//! - Les champs sensibles sont chiffrés en AES-256-GCM (crate RustCrypto `aes-gcm`)
//!   avec un nonce aléatoire de 96 bits et des données associées qui lient le chiffré
//!   à son dossier, sa table, sa colonne et sa ligne : un chiffré déplacé est refusé.
//!
//! Format d'un chiffré : `0x01 | nonce (12 o) | chiffré + étiquette (16 o)`.

use std::fmt;
use std::path::Path;

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use paie_types::DossierId;
use sha2::{Digest, Sha256};
use snafu::{OptionExt, ResultExt, ensure};
use zeroize::Zeroizing;

use crate::erreur::{
    AleaSnafu, ChiffrementSnafu, DechiffrementSnafu, KekFormatSnafu, KekIllisibleSnafu, Resultat,
};

const VERSION_FORMAT: u8 = 1;
const TAILLE_NONCE: usize = 12;
pub(crate) const TAILLE_CLE: usize = 32;
/// Taille maximale du fichier de KEK : 64 chiffres hexadécimaux et un saut de ligne.
const TAILLE_FICHIER_KEK: usize = 2 * TAILLE_CLE + 1;

/// Clé maîtresse (KEK). Jamais affichée ; effacée de la mémoire à la libération.
pub struct Kek {
    cle: Zeroizing<[u8; TAILLE_CLE]>,
    empreinte: String,
}

impl fmt::Debug for Kek {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Kek")
            .field("empreinte", &self.empreinte)
            .finish_non_exhaustive()
    }
}

impl Kek {
    /// Construit une KEK à partir de ses 32 octets. L'appelant reste responsable d'effacer
    /// sa propre copie.
    #[must_use]
    pub fn depuis_octets(octets: &[u8; TAILLE_CLE]) -> Self {
        let mut cle = Zeroizing::new([0_u8; TAILLE_CLE]);
        cle.copy_from_slice(octets);
        Self::depuis_cle(cle)
    }

    fn depuis_cle(cle: Zeroizing<[u8; TAILLE_CLE]>) -> Self {
        let mut h = Sha256::new();
        h.update(b"libre-paie/kek/v1");
        h.update(cle.as_slice());
        let empreinte = hex(h.finalize().iter().take(8).copied());
        Self { cle, empreinte }
    }

    /// Lit la KEK dans un fichier : 64 chiffres hexadécimaux, au plus un saut de ligne
    /// final. Le chemin doit mener (liens suivis) à un fichier ordinaire. Sous Unix, seuls les
    /// modes `0400` et `0600` sont admis : tout bit d'exécution, spécial, ou d'accès du groupe
    /// ou des autres est refusé.
    ///
    /// Le chemin n'est résolu qu'une fois : le type et le mode sont lus sur le descripteur
    /// ouvert, celui-là même qui est lu ensuite. Sous Unix, l'ouverture est non bloquante
    /// (`O_NONBLOCK`) : un FIFO, même sans écrivain, est refusé par le contrôle du type au lieu
    /// de bloquer le démarrage. La lecture est bornée à 66 octets : un fichier de plus de
    /// 65 octets est refusé sans être lu en entier.
    ///
    /// # Errors
    /// Fichier illisible, trop ouvert ou mal formé.
    pub fn depuis_fichier(chemin: &Path) -> Resultat<Self> {
        lire_cle_fichier(chemin, QUOI_KEK).map(Self::depuis_cle)
    }

    /// Lit au plus 66 octets de `lecteur` ; plus de 65 est un format refusé.
    #[cfg(test)]
    fn depuis_lecteur(lecteur: &mut impl std::io::Read) -> Resultat<Self> {
        cle_depuis_lecteur(lecteur, QUOI_KEK).map(Self::depuis_cle)
    }

    /// Lit une KEK écrite en 64 chiffres hexadécimaux (au plus un saut de ligne final).
    ///
    /// # Errors
    /// [`crate::ErreurStockage::KekFormat`] si le texte n'a pas cette forme.
    pub fn depuis_hex(texte: &str) -> Resultat<Self> {
        cle_depuis_hex(texte, QUOI_KEK).map(Self::depuis_cle)
    }

    /// Empreinte publique de la KEK (8 premiers octets de SHA-256, préfixés), stockée
    /// avec chaque DEK pour détecter une KEK erronée sans tenter de déchiffrer.
    #[must_use]
    pub fn empreinte(&self) -> &str {
        &self.empreinte
    }

    pub(crate) fn envelopper(&self, dossier: DossierId, dek: &Dek) -> Resultat<Vec<u8>> {
        chiffrer(&self.cle, &aad_dek(dossier), dek.0.as_slice())
    }

    pub(crate) fn desenvelopper(&self, dossier: DossierId, enveloppe: &[u8]) -> Resultat<Dek> {
        let clair = dechiffrer(&self.cle, &aad_dek(dossier), enveloppe)?;
        ensure!(clair.len() == TAILLE_CLE, DechiffrementSnafu);
        let mut octets = Zeroizing::new([0_u8; TAILLE_CLE]);
        octets.copy_from_slice(&clair);
        Ok(Dek(octets))
    }
}

/// Nom de la KEK dans les messages d'erreur.
const QUOI_KEK: &str = "KEK";

/// Lit une clé de 256 bits dans un fichier, selon les règles de [`Kek::depuis_fichier`] ;
/// `quoi` nomme la clé dans les erreurs.
pub(crate) fn lire_cle_fichier(
    chemin: &Path,
    quoi: &'static str,
) -> Resultat<Zeroizing<[u8; TAILLE_CLE]>> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut fichier = options.open(chemin).context(KekIllisibleSnafu { quoi })?;
    let meta = fichier.metadata().context(KekIllisibleSnafu { quoi })?;
    ensure!(meta.is_file(), crate::erreur::KekNonFichierSnafu { quoi });
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode() & 0o7777;
        ensure!(
            mode & 0o7177 == 0,
            crate::erreur::KekPermissionsSnafu { quoi, mode }
        );
    }
    cle_depuis_lecteur(&mut fichier, quoi)
}

/// Lit au plus 66 octets de `lecteur` ; plus de 65 est un format refusé.
fn cle_depuis_lecteur(
    lecteur: &mut impl std::io::Read,
    quoi: &'static str,
) -> Resultat<Zeroizing<[u8; TAILLE_CLE]>> {
    let mut tampon = Zeroizing::new([0_u8; TAILLE_FICHIER_KEK + 1]);
    let mut lus = 0_usize;
    loop {
        let reste = tampon.get_mut(lus..).context(KekFormatSnafu { quoi })?;
        if reste.is_empty() {
            break;
        }
        let n = match lecteur.read(reste) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e).context(KekIllisibleSnafu { quoi }),
        };
        if n == 0 {
            break;
        }
        lus = lus.checked_add(n).context(KekFormatSnafu { quoi })?;
    }
    ensure!(lus <= TAILLE_FICHIER_KEK, KekFormatSnafu { quoi });
    let octets = tampon.get(..lus).context(KekFormatSnafu { quoi })?;
    let texte = std::str::from_utf8(octets)
        .ok()
        .context(KekFormatSnafu { quoi })?;
    cle_depuis_hex(texte, quoi)
}

/// Lit une clé écrite en 64 chiffres hexadécimaux (au plus un saut de ligne final).
pub(crate) fn cle_depuis_hex(
    texte: &str,
    quoi: &'static str,
) -> Resultat<Zeroizing<[u8; TAILLE_CLE]>> {
    let texte = texte.strip_suffix('\n').unwrap_or(texte);
    ensure!(
        texte.len() == 2 * TAILLE_CLE && texte.bytes().all(|o| o.is_ascii_hexdigit()),
        KekFormatSnafu { quoi }
    );
    let mut octets = Zeroizing::new([0_u8; TAILLE_CLE]);
    for (i, octet) in octets.iter_mut().enumerate() {
        let debut = i.checked_mul(2).context(KekFormatSnafu { quoi })?;
        let fin = debut.checked_add(2).context(KekFormatSnafu { quoi })?;
        let paire = texte.get(debut..fin).context(KekFormatSnafu { quoi })?;
        *octet = u8::from_str_radix(paire, 16)
            .ok()
            .context(KekFormatSnafu { quoi })?;
    }
    Ok(octets)
}

/// Clé de données d'un dossier (DEK), en clair uniquement en mémoire.
pub(crate) struct Dek(Zeroizing<[u8; TAILLE_CLE]>);

impl fmt::Debug for Dek {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Dek(<masquée>)")
    }
}

impl Dek {
    pub(crate) fn generer() -> Resultat<Self> {
        let mut octets = Zeroizing::new([0_u8; TAILLE_CLE]);
        getrandom::fill(octets.as_mut_slice())
            .ok()
            .context(AleaSnafu)?;
        Ok(Self(octets))
    }

    pub(crate) fn chiffrer(&self, aad: &[u8], clair: &[u8]) -> Resultat<Vec<u8>> {
        chiffrer(&self.0, aad, clair)
    }

    pub(crate) fn dechiffrer(&self, aad: &[u8], chiffre: &[u8]) -> Resultat<Zeroizing<Vec<u8>>> {
        dechiffrer(&self.0, aad, chiffre)
    }
}

/// 16 octets aléatoires du système (identifiants de ligne).
pub(crate) fn octets_aleatoires() -> Resultat<[u8; 16]> {
    let mut octets = [0_u8; 16];
    getrandom::fill(&mut octets).ok().context(AleaSnafu)?;
    Ok(octets)
}

fn chiffrer(cle: &[u8; TAILLE_CLE], aad: &[u8], clair: &[u8]) -> Resultat<Vec<u8>> {
    let chiffreur = Aes256Gcm::new_from_slice(cle)
        .ok()
        .context(ChiffrementSnafu)?;
    let mut nonce = [0_u8; TAILLE_NONCE];
    getrandom::fill(&mut nonce).ok().context(AleaSnafu)?;
    let corps = chiffreur
        .encrypt(&Nonce::from(nonce), Payload { msg: clair, aad })
        .ok()
        .context(ChiffrementSnafu)?;
    let mut sortie = Vec::with_capacity(
        1_usize
            .saturating_add(TAILLE_NONCE)
            .saturating_add(corps.len()),
    );
    sortie.push(VERSION_FORMAT);
    sortie.extend_from_slice(&nonce);
    sortie.extend_from_slice(&corps);
    Ok(sortie)
}

fn dechiffrer(cle: &[u8; TAILLE_CLE], aad: &[u8], chiffre: &[u8]) -> Resultat<Zeroizing<Vec<u8>>> {
    let (version, reste) = chiffre.split_first().context(DechiffrementSnafu)?;
    ensure!(*version == VERSION_FORMAT, DechiffrementSnafu);
    let (nonce, corps) = reste
        .split_at_checked(TAILLE_NONCE)
        .context(DechiffrementSnafu)?;
    let nonce: [u8; TAILLE_NONCE] = nonce.try_into().ok().context(DechiffrementSnafu)?;
    let chiffreur = Aes256Gcm::new_from_slice(cle)
        .ok()
        .context(DechiffrementSnafu)?;
    let clair = chiffreur
        .decrypt(&Nonce::from(nonce), Payload { msg: corps, aad })
        .ok()
        .context(DechiffrementSnafu)?;
    Ok(Zeroizing::new(clair))
}

fn longueur_prefixee(sortie: &mut Vec<u8>, octets: &[u8]) -> Resultat<()> {
    let n = u32::try_from(octets.len())
        .ok()
        .context(crate::erreur::HorsBornesSnafu {
            quoi: "longueur de données associées",
        })?;
    sortie.extend_from_slice(&n.to_be_bytes());
    sortie.extend_from_slice(octets);
    Ok(())
}

fn aad_dek(dossier: DossierId) -> Vec<u8> {
    let mut aad = b"libre-paie/dek/v1".to_vec();
    aad.extend_from_slice(&dossier.octets());
    aad
}

/// Données associées d'un champ : dossier, table, colonne, ligne.
pub(crate) fn aad_champ(
    dossier: DossierId,
    table: &str,
    colonne: &str,
    ligne: [u8; 16],
) -> Resultat<Vec<u8>> {
    let mut aad = b"libre-paie/champ/v1".to_vec();
    aad.extend_from_slice(&dossier.octets());
    longueur_prefixee(&mut aad, table.as_bytes())?;
    longueur_prefixee(&mut aad, colonne.as_bytes())?;
    aad.extend_from_slice(&ligne);
    Ok(aad)
}

/// Données associées d'un document chiffré : dossier, nature, objet, version. Un chiffré copié
/// vers un autre dossier, une autre nature, un autre objet ou une autre version (ancienne version
/// remise en place) est refusé au déchiffrement.
pub(crate) fn aad_document(
    dossier: DossierId,
    nature: &str,
    objet: [u8; 16],
    version: i64,
) -> Resultat<Vec<u8>> {
    let mut aad = b"libre-paie/document/v1".to_vec();
    aad.extend_from_slice(&dossier.octets());
    longueur_prefixee(&mut aad, nature.as_bytes())?;
    aad.extend_from_slice(&objet);
    aad.extend_from_slice(&version.to_be_bytes());
    Ok(aad)
}

/// Données associées d'une entrée du registre : dossier, séquence, nature.
pub(crate) fn aad_registre(dossier: DossierId, sequence: i64, nature: &str) -> Resultat<Vec<u8>> {
    let mut aad = b"libre-paie/registre/v1".to_vec();
    aad.extend_from_slice(&dossier.octets());
    aad.extend_from_slice(&sequence.to_be_bytes());
    longueur_prefixee(&mut aad, nature.as_bytes())?;
    Ok(aad)
}

pub(crate) fn hex(octets: impl IntoIterator<Item = u8>) -> String {
    use fmt::Write;
    let mut s = String::new();
    for o in octets {
        let _ = write!(s, "{o:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier(n: u8) -> DossierId {
        DossierId::depuis_octets([n; 16])
    }

    #[test]
    fn aller_retour_champ() {
        let dek = Dek::generer().unwrap();
        let aad = aad_champ(dossier(1), "salarie", "nir", [9; 16]).unwrap();
        let c = dek.chiffrer(&aad, b"secret").unwrap();
        assert_eq!(dek.dechiffrer(&aad, &c).unwrap().as_slice(), b"secret");
    }

    #[test]
    fn sec_crypto_chiffre_deplace_refuse() {
        let dek = Dek::generer().unwrap();
        let aad = aad_champ(dossier(1), "salarie", "nir", [9; 16]).unwrap();
        let c = dek.chiffrer(&aad, b"secret").unwrap();
        // Contrôle positif : la bonne adresse déchiffre.
        assert!(dek.dechiffrer(&aad, &c).is_ok());
        for autre in [
            aad_champ(dossier(2), "salarie", "nir", [9; 16]).unwrap(),
            aad_champ(dossier(1), "salarie", "iban", [9; 16]).unwrap(),
            aad_champ(dossier(1), "salarie", "nir", [8; 16]).unwrap(),
        ] {
            assert!(dek.dechiffrer(&autre, &c).is_err());
        }
        let autre_dek = Dek::generer().unwrap();
        assert!(autre_dek.dechiffrer(&aad, &c).is_err());
    }

    #[test]
    fn chiffre_altere_refuse() {
        let dek = Dek::generer().unwrap();
        let aad = b"x".to_vec();
        let mut c = dek.chiffrer(&aad, b"secret").unwrap();
        let dernier = c.last_mut().unwrap();
        *dernier ^= 1;
        assert!(dek.dechiffrer(&aad, &c).is_err());
        assert!(dek.dechiffrer(&aad, &[]).is_err());
        assert!(dek.dechiffrer(&aad, &[2; 40]).is_err());
    }

    #[test]
    fn enveloppe_liee_au_dossier() {
        let kek = Kek::depuis_octets(&[3; 32]);
        let dek = Dek::generer().unwrap();
        let env = kek.envelopper(dossier(1), &dek).unwrap();
        let rendue = kek.desenvelopper(dossier(1), &env).unwrap();
        assert_eq!(*rendue.0, *dek.0);
        assert!(kek.desenvelopper(dossier(2), &env).is_err());
        assert!(
            Kek::depuis_octets(&[4; 32])
                .desenvelopper(dossier(1), &env)
                .is_err()
        );
    }

    #[test]
    fn sec_crypto_aad_registre_liee_a_la_sequence() {
        let dek = Dek::generer().unwrap();
        let aad = aad_registre(dossier(1), 2, "bulletin").unwrap();
        let c = dek.chiffrer(&aad, b"bulletin 2").unwrap();
        // Contrôle positif : même dossier, même séquence, même nature.
        assert!(dek.dechiffrer(&aad, &c).is_ok());
        for autre in [
            aad_registre(dossier(1), 3, "bulletin").unwrap(),
            aad_registre(dossier(1), 2, "dsn").unwrap(),
            aad_registre(dossier(2), 2, "bulletin").unwrap(),
        ] {
            assert!(dek.dechiffrer(&autre, &c).is_err());
        }
    }

    #[cfg(unix)]
    fn fichier_kek(nom: &str, mode: u32) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let rep = std::env::temp_dir().join(format!("lp-kek-{}-{nom}", std::process::id()));
        std::fs::create_dir_all(&rep).unwrap();
        let chemin = rep.join("kek");
        let _ = std::fs::remove_file(&chemin);
        std::fs::write(&chemin, "ab".repeat(32) + "\n").unwrap();
        std::fs::set_permissions(&chemin, std::fs::Permissions::from_mode(mode)).unwrap();
        chemin
    }

    #[cfg(unix)]
    #[test]
    fn sec_kek_fichier_droits() {
        // Contrôles positifs : 0400 et 0600.
        for mode in [0o400, 0o600] {
            let c = fichier_kek(&format!("{mode:o}"), mode);
            assert!(Kek::depuis_fichier(&c).is_ok(), "mode {mode:o}");
        }
        for mode in [0o440, 0o644, 0o604, 0o700, 0o4600] {
            let c = fichier_kek(&format!("{mode:o}"), mode);
            assert!(
                matches!(
                    Kek::depuis_fichier(&c),
                    Err(crate::ErreurStockage::KekPermissions { .. })
                ),
                "mode {mode:o}"
            );
        }
        let absent = std::env::temp_dir().join(format!("lp-kek-absent-{}", std::process::id()));
        assert!(matches!(
            Kek::depuis_fichier(&absent),
            Err(crate::ErreurStockage::KekIllisible { .. })
        ));
        let rep = fichier_kek("rep", 0o600);
        let rep = rep.parent().unwrap();
        assert!(matches!(
            Kek::depuis_fichier(rep),
            Err(crate::ErreurStockage::KekNonFichier { .. })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn sec_kek_fichier_lecture_bornee_et_descripteur() {
        let valide = fichier_kek("borne", 0o600);
        let rep = valide.parent().unwrap().to_path_buf();
        // Contrôle positif : un lien vers un fichier conforme est suivi.
        let lien = rep.join("lien");
        let _ = std::fs::remove_file(&lien);
        std::os::unix::fs::symlink(&valide, &lien).unwrap();
        assert!(Kek::depuis_fichier(&lien).is_ok());
        // Un lien vers un fichier spécial sans fin est refusé sur le descripteur, sans lecture.
        let zero = rep.join("zero");
        let _ = std::fs::remove_file(&zero);
        std::os::unix::fs::symlink("/dev/zero", &zero).unwrap();
        assert!(matches!(
            Kek::depuis_fichier(&zero),
            Err(crate::ErreurStockage::KekNonFichier { .. })
        ));
        // Un fichier ordinaire trop long : refusé, quelle que soit sa taille.
        use std::os::unix::fs::PermissionsExt;
        for longueur in [TAILLE_FICHIER_KEK + 1, 1 << 20] {
            let long = rep.join(format!("long-{longueur}"));
            let _ = std::fs::remove_file(&long);
            let mut texte = "ab".repeat(32) + "\n";
            texte.push_str(&"a".repeat(longueur - texte.len()));
            std::fs::write(&long, texte).unwrap();
            std::fs::set_permissions(&long, std::fs::Permissions::from_mode(0o600)).unwrap();
            assert!(
                matches!(
                    Kek::depuis_fichier(&long),
                    Err(crate::ErreurStockage::KekFormat { .. })
                ),
                "{longueur}"
            );
        }
        // Exactement la taille maximale : accepté.
        assert_eq!(
            std::fs::metadata(&valide).unwrap().len(),
            TAILLE_FICHIER_KEK as u64
        );
    }

    #[cfg(unix)]
    #[test]
    fn sec_kek_fifo_refuse_sans_blocage() {
        let rep = fichier_kek("fifo", 0o600);
        let rep = rep.parent().unwrap().to_path_buf();
        let fifo = rep.join("fifo");
        let _ = std::fs::remove_file(&fifo);
        let cree = std::process::Command::new("mkfifo")
            .arg("-m")
            .arg("600")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(cree.success());
        let lien = rep.join("lien-fifo");
        let _ = std::fs::remove_file(&lien);
        std::os::unix::fs::symlink(&fifo, &lien).unwrap();
        for chemin in [fifo, lien] {
            // Sans écrivain, une ouverture bloquante ne rendrait jamais la main : l'appel se fait
            // dans un fil, attendu au plus quelques secondes.
            let (envoi, reception) = std::sync::mpsc::channel();
            let c = chemin.clone();
            std::thread::spawn(move || {
                let _ = envoi.send(Kek::depuis_fichier(&c));
            });
            let r = reception
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap_or_else(|_| panic!("ouverture bloquée sur le FIFO {chemin:?}"));
            assert!(
                matches!(r, Err(crate::ErreurStockage::KekNonFichier { .. })),
                "{chemin:?} : {r:?}"
            );
        }
    }

    #[test]
    fn sec_kek_lecture_bornee() {
        // Un lecteur sans fin : la lecture s'arrête d'elle-même et refuse.
        assert!(matches!(
            Kek::depuis_lecteur(&mut std::io::repeat(b'a')),
            Err(crate::ErreurStockage::KekFormat { .. })
        ));
        // Contrôle positif : exactement 65 octets conformes.
        let texte = "ab".repeat(32) + "\n";
        assert_eq!(texte.len(), TAILLE_FICHIER_KEK);
        assert!(Kek::depuis_lecteur(&mut texte.as_bytes()).is_ok());
        let plus_un = texte + "\n";
        assert!(matches!(
            Kek::depuis_lecteur(&mut plus_un.as_bytes()),
            Err(crate::ErreurStockage::KekFormat { .. })
        ));
    }

    #[test]
    fn kek_hex() {
        let texte = "00".repeat(31) + "ff\n";
        let kek = Kek::depuis_hex(&texte).unwrap();
        assert_eq!(kek.cle[31], 0xff);
        assert!(Kek::depuis_hex(&"00".repeat(31)).is_err());
        assert!(Kek::depuis_hex(&("zz".to_owned() + &"00".repeat(31))).is_err());
        assert!(Kek::depuis_hex(&("00".repeat(32) + "\n\n")).is_err());
        assert!(!format!("{kek:?}").contains(texte.trim()));
        // L'empreinte publique : 16 chiffres hexadécimaux, propres à la clé, visibles en Debug.
        let empreinte = kek.empreinte().to_owned();
        assert_eq!(empreinte.len(), 16);
        assert!(empreinte.bytes().all(|o| o.is_ascii_hexdigit()));
        assert_ne!(Kek::depuis_octets(&[1; 32]).empreinte(), empreinte);
        assert_eq!(Kek::depuis_hex(&texte).unwrap().empreinte(), empreinte);
        assert!(format!("{kek:?}").contains(&empreinte));
        assert_eq!(format!("{:?}", Dek::generer().unwrap()), "Dek(<masquée>)");
        assert_eq!(hex([0x0a_u8, 0xff]), "0aff");
    }

    fn refuse(r: Resultat<Zeroizing<Vec<u8>>>) -> bool {
        matches!(r, Err(crate::ErreurStockage::Dechiffrement))
    }

    #[test]
    fn format_et_nonce_frais() {
        let dek = Dek::generer().unwrap();
        let aad = b"x".to_vec();
        let a = dek.chiffrer(&aad, b"secret").unwrap();
        let b = dek.chiffrer(&aad, b"secret").unwrap();
        // Version, nonce de 12 octets, chiffré de même longueur que le clair, étiquette de 16.
        assert_eq!(a.len(), 1 + TAILLE_NONCE + 6 + 16);
        assert_eq!(a[0], VERSION_FORMAT);
        // Deux chiffrements du même clair : nonces et chiffrés distincts.
        assert_ne!(a[1..=TAILLE_NONCE], b[1..=TAILLE_NONCE]);
        assert_ne!(a, b);
        assert!(!a.windows(6).any(|w| w == b"secret"));
        assert_eq!(dek.dechiffrer(&aad, &b).unwrap().as_slice(), b"secret");
        // Clair vide : seulement l'en-tête et l'étiquette.
        let vide = dek.chiffrer(&aad, b"").unwrap();
        assert_eq!(vide.len(), 1 + TAILLE_NONCE + 16);
        assert!(dek.dechiffrer(&aad, &vide).unwrap().is_empty());
    }

    #[test]
    fn erreurs_typees_du_dechiffrement() {
        let dek = Dek::generer().unwrap();
        let aad = b"x".to_vec();
        let c = dek.chiffrer(&aad, b"secret").unwrap();
        // Contrôle positif.
        assert!(dek.dechiffrer(&aad, &c).is_ok());
        // Chaque octet altéré (version, nonce, corps, étiquette) : refus typé.
        for i in 0..c.len() {
            let mut altere = c.clone();
            altere[i] ^= 0x80;
            assert!(refuse(dek.dechiffrer(&aad, &altere)), "octet {i}");
        }
        // Tronqué à chaque longueur, vide compris.
        for n in 0..c.len() {
            assert!(refuse(dek.dechiffrer(&aad, &c[..n])), "longueur {n}");
        }
        // Prolongé.
        let mut long = c.clone();
        long.push(0);
        assert!(refuse(dek.dechiffrer(&aad, &long)));
        // Mauvaises données associées, mauvaise clé.
        assert!(refuse(dek.dechiffrer(b"y", &c)));
        assert!(refuse(Dek::generer().unwrap().dechiffrer(&aad, &c)));
    }

    #[test]
    fn erreurs_typees_de_l_enveloppe() {
        let kek = Kek::depuis_octets(&[3; 32]);
        let dek = Dek::generer().unwrap();
        let env = kek.envelopper(dossier(1), &dek).unwrap();
        let typee = |r: Resultat<Dek>| matches!(r, Err(crate::ErreurStockage::Dechiffrement));
        assert!(typee(kek.desenvelopper(dossier(2), &env)));
        assert!(typee(
            Kek::depuis_octets(&[4; 32]).desenvelopper(dossier(1), &env)
        ));
        // Une enveloppe valide d'un clair qui n'a pas la taille d'une clé est refusée.
        let courte = chiffrer(&kek.cle, &aad_dek(dossier(1)), &[0; 31]).unwrap();
        assert!(typee(kek.desenvelopper(dossier(1), &courte)));
        // Une DEK enveloppée par la KEK ne se confond pas avec un champ de dossier.
        let aad = aad_champ(dossier(1), "salarie", "nir", [0; 16]).unwrap();
        assert!(refuse(dek.dechiffrer(&aad, &env)));
    }

    #[test]
    fn domaines_des_donnees_associees_disjoints() {
        let d = dossier(1);
        let champ = aad_champ(d, "a", "b", [0; 16]).unwrap();
        let registre = aad_registre(d, 0, "a").unwrap();
        let dek = aad_dek(d);
        let document = aad_document(d, "a", [0; 16], 1).unwrap();
        assert!(document.starts_with(b"libre-paie/document/v1"));
        assert_ne!(
            aad_document(d, "a", [0; 16], 1).unwrap(),
            aad_document(d, "a", [0; 16], 2).unwrap(),
            "la version est liée"
        );
        assert_ne!(
            aad_document(d, "a", [0; 16], 1).unwrap(),
            aad_document(d, "a", [1; 16], 1).unwrap(),
            "l'objet est lié"
        );
        assert!(champ.starts_with(b"libre-paie/champ/v1"));
        assert!(registre.starts_with(b"libre-paie/registre/v1"));
        assert!(dek.starts_with(b"libre-paie/dek/v1"));
        // Longueurs préfixées : déplacer un octet de la table vers la colonne change l'AAD.
        assert_ne!(
            aad_champ(d, "ab", "c", [0; 16]).unwrap(),
            aad_champ(d, "a", "bc", [0; 16]).unwrap()
        );
    }

    #[test]
    fn erreur_kek_format_typee() {
        for texte in [
            "",
            "\n",
            &"0".repeat(63),
            &"0".repeat(65),
            &("g".repeat(64)),
        ] {
            assert!(
                matches!(
                    Kek::depuis_hex(texte),
                    Err(crate::ErreurStockage::KekFormat { .. })
                ),
                "{texte:?}"
            );
        }
        // Majuscules admises (chiffres hexadécimaux), espaces refusés.
        assert!(Kek::depuis_hex(&"AB".repeat(32)).is_ok());
        assert!(matches!(
            Kek::depuis_hex(&format!(" {}a", "ab".repeat(31))),
            Err(crate::ErreurStockage::KekFormat { .. })
        ));
    }
}
