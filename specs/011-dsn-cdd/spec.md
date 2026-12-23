# Spécification : déclarer un CDD de droit privé dans la DSN mensuelle d'essai

**Issue** : « DSN : déclarer les CDD (date de fin prévisionnelle S21.G00.40.010) ».

## Problème
Le générateur n'émet ni la date de fin prévisionnelle (`S21.G00.40.010`) ni le motif de recours (`S21.G00.40.021`) : le contrôle `S21.G00.40.010/CCH-12` refuse toute DSN qui contient un CDD. Aucun CDD n'est déclarable. La DPAE d'essai prend, elle, la date de fin de la fiche de paie comme fin prévisionnelle : les deux déclarations ne lisent pas la même donnée.

## Parcours utilisateur (le gestionnaire du cabinet)
1. Sur l'écran des déclarations du salarié (contrat au sens DSN), il choisit la nature 02 (CDD de droit privé), saisit la date de fin prévisionnelle et choisit le motif de recours dans une liste sans valeur présélectionnée.
2. Il confirme, calcule, ouvre la DSN d'essai : le bloc contrat porte la nature, la date et le motif ; le fichier est relu sans anomalie bloquante.
3. La DPAE d'essai du même salarié porte la même date de fin prévisionnelle.

## Exigences
- E1. Date de fin prévisionnelle et motif de recours sont **obligatoires** pour un CDD de droit privé, **refusés** pour une nature sans terme ; aucune valeur par défaut, ni dans l'écran ni dans le générateur.
- E2. Codes contrôlés par la norme P27V01 (énumération de `S21.G00.40.021`, type date de `S21.G00.40.010`) ; rubriques émises à leur place dans le bloc.
- E3. Périmètre fermé, échec fermé : seule la nature 02 parmi les natures à fin prévisionnelle (`CCH-12` : 02, 03, 10, 29, 70, 92) ; motifs de recours 01, 02, 12, 13 (remplacement et accroissement temporaire d'activité, C. trav. art. L1242-2, 1° et 2°). Contrat de mission (travail temporaire), CDD d'usage, saisonnier, à objet défini, d'insertion, public, maritime, stage : refusés avec leur motif.
- E4. Fin prévisionnelle dans le mois déclaré ou avant lui : refus (le bloc « Fin du contrat » `S21.G00.62`, l'indemnité de fin de contrat et l'indemnité compensatrice de congés ne sont pas pris en charge). Fin antérieure au début du contrat : refus.
- E5. Le CDD au barème du PAS reste refusé (question juridique ouverte sur `S21.G00.50.008`).
- E6. DPAE : la fin prévisionnelle est celle des données déclaratives du contrat, la même que dans la DSN ; jamais la date de fin de la fiche de paie.
- E7. Stockage : les deux champs vivent dans le document déclaratif chiffré du dossier (mémoire et PostgreSQL) ; isolation prouvée par `tenant_*` et `tenant_pg_*` avec contrôle positif.
- E8. Fixture DSN d'essai d'un CDD relue par le validateur natif puis par DSN-Val en local, sans anomalie.

## Hors périmètre (refus explicite)
Fin de contrat dans le mois (`S21.G00.62`), indemnité de fin de contrat (C. trav. art. L1243-8), contrat de travail temporaire, CDD d'usage et ses éventuelles contributions propres, CDD de droit public, renouvellement (une nouvelle date se saisit à la main).
