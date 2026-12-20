# Plan : paramètres de 2027

**Spec** : `specs/010-parametres-2027/spec.md`. **ADR** : ADR-0007 (référentiel bitemporel, non émissible), ADR-0009 (format, statut dérivé, entrées jamais modifiées).

**Constitution** : aucun taux en dur (valeurs dans `referentiel/` seulement) ; échec fermé (aucune valeur par défaut, aucune reconduction) ; ne pas deviner le droit (le SMIC de référence 2027 est ambigu : il reste une question juridique, à trancher par le mainteneur) ; tests hors ligne.

**Sources** (consultées le 20/12/2026) :
- JORF, données ouvertes de la DILA, mises à jour quotidiennes du 08/11 au 20/12/2026, titres et textes parcourus : arrêté du 18/11/2026 (plafond 2027, JORFTEXT000055159295) ; décrets n° 2026-1082 (SMIC au 01/12/2026) et n° 2026-1196 (Mayotte au 01/01/2027) ; décret n° 2026-1037 (dérogation de branche de la RGDU) ; avis du Haut Conseil des finances publiques du 17/12/2026 (projets de loi de finances et de financement pour 2027 en cours d'examen) ; aucun décret de relèvement du SMIC métropolitain au 01/01/2027, aucun texte paru depuis le décret n° 2026-1037 sur le SMIC de référence 2027 de la RGDU, dont la lecture reste ambiguë (décret n° 2026-1037, art. 1er, II, 1° et art. 3, II, contre décret n° 2026-509, art. 2), aucune loi de finances ni de financement pour 2027.
- LEGI (`fixtures/sources/regles/parametres-2027.txt`) : CSS D. 242-19, C. trav. L. 3121-41, CGI 81, 19°.
- Circulaire Agirc-Arrco 2026-4-SG-DRJ du 19/11/2026, « Paramètres 2027 » (agirc-arrco.fr) : citée, non copiée (licence non ouverte).

## Démarche

```mermaid
flowchart LR
  I[inventaire : résolution au 01/01 et au 31/01/2027] --> P{texte publié ?}
  P -->|oui| S[nouvelle entrée, non_validee, test regle_*]
  P -->|non| A[issue action-humaine, échec fermé]
  S --> T[test : liste figée des absences]
  A --> T
  T --> M[paie de janvier 2027 : seul paramètre absent + contrôle positif]
```

## Tests
- `crates/paie-referentiel/tests/parametres_2027.rs` : valeurs Agirc-Arrco 2027, cohérence des taux effectifs, plafonds annuel et horaire déduits de D. 242-19, liste des absences, échec fermé du SMIC de référence.
- `crates/paie-moteur/tests/janvier_2027.rs` : ETAM et cadre au forfait jours en janvier 2027, seul `rgdu-smic-reference-horaire` manque ; contrôle positif avec une valeur fictive en mémoire.
