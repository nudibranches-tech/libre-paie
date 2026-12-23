# Spécification : explication du bulletin (première fonction d'IA)

**Issue** : « feat(ia): explication du bulletin, garde-fou déterministe et repli sans IA ». Fonction F1 de l'[ADR-0011](../../docs/adr/ADR-0011-fonctions-ia-internes.md) ; décisions dans l'[ADR-0024](../../docs/adr/ADR-0024-explication-bulletin-ia.md).

## Problème
Un bulletin clarifié reste difficile à lire pour un salarié ou un dirigeant de PME, et le gestionnaire passe du temps à l'expliquer. La justification du moteur existe (dépliable jusqu'à l'article), mais elle est technique. Une reformulation par un modèle de langage aiderait, à condition qu'elle ne puisse jamais écrire un montant ni un taux, ni toucher à un sujet interdit.

## Parcours utilisateur
1. Le gestionnaire ouvre l'écran 06 (bulletin) et clique sur « Expliquer ce bulletin ».
2. Si l'IA locale est configurée, il reçoit, ligne par ligne, un texte reformulé, marqué « IA », sous la mention « Texte généré par une IA locale, les montants font foi sur le bulletin. ». Chaque ligne garde ses sources (article, règle, paramètres), affichées par le logiciel.
3. Si l'IA est éteinte, absente, lente, ou si sa réponse est écartée par le contrôle, il reçoit l'explication établie par le logiciel (gabarit par ligne, avec ses sources), et la raison du repli.
4. Un salarié, un employeur ou un manager qui lit le bulletin peut aussi cliquer : il reçoit toujours l'explication du logiciel, jamais un texte généré.

## Exigences
- E1. **Aucun nombre écrit par le modèle.** Une valeur ne s'écrit que par un jeton d'un champ de la ligne expliquée, remplacé par le code par la valeur imprimée. Tout chiffre, nombre en lettres, ordinal, date, nom de mois ou de jour, fraction, monnaie ou pourcentage hors jeton rejette la réponse.
- E2. **Tout nombre du texte final est imprimé tel quel sur la ligne** : seconde barrière, indépendante de la première.
- E3. **Sujets interdits** : santé du salarié, évaluation de la personne (performance, comportement, compétences…) rejettent la réponse. Les lignes qui révèlent un état de santé (absence maladie, maintien de salaire, toute rubrique inconnue) n'entrent jamais dans un prompt.
- E4. **Pseudonymisation** : ni nom, ni matricule, ni employeur, ni SIRET, ni adresse dans l'entrée ; refus de transmettre une entrée qui contient un motif de NIR, d'IBAN ou un nom (l'explication du logiciel reste).
- E5. **Repli** : toute faute rejette toute la réponse ; l'explication déterministe existe toujours.
- E6. **Configuration** : désactivée par défaut ; URL, modèle, fichier de clé, délai par l'environnement ; échec fermé au démarrage sur une configuration incomplète ou contradictoire ; `https` hors boucle locale ; clé jamais affichée.
- E7. **Client borné** : rustls + ring, délai et taille de réponse bornés, modèle annoncé vérifié, sortie stricte (champs inconnus refusés), sel de cache propre au dossier.
- E8. **Droits** : action `ExpliquerBulletinIa` réservée au responsable et au gestionnaire du cabinet ; isolation des tenants (404, aucun appel au modèle) avec contrôle positif.
- E9. **Journal d'audit** sans donnée personnelle : action journalisée avant l'appel ; issue, motif, modèle, version du gabarit, durée et jetons après.
- E10. **Évaluation** sans vrai modèle en CI : passerelle simulée en processus, réponses hostiles fabriquées, réponse « idéale » sur tous les bulletins de référence (taux de faux refus).

## Hors périmètre
Validation humaine d'un texte avant lecture par le salarié, file asynchrone, cache des explications et empreinte HMAC par dossier, explication d'une seule ligne, contrôle de CI `barriere-ia`, choix du modèle (évaluation de nuit).
