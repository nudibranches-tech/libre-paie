# ADR-0006 : IA locale, jamais dans le calcul

- Statut : acceptée

## Décision
- L'IA **propose**, un humain **valide**, le moteur déterministe **applique**. L'IA ne produit jamais un montant ou un taux. Elle ne note pas les salariés, n'infère rien sur la santé et ne transmet rien à un organisme.
- Modèles ouverts sous licence Apache-2.0, servis par la plateforme d'hébergement. Ils sont joints par le port `LlmBackend` (HTTP compatible OpenAI), avec des sorties contraintes par un JSON Schema dérivé des types Rust. Toute valeur extraite cite sa source, et la citation est vérifiée mot pour mot.
- Aucune donnée de paie dans les prompts quand ce n'est pas nécessaire, et jamais de NIR. Aucun entraînement sur les données des tenants.
- L'IA n'est **pas** sur le chemin critique de janvier 2027. Elle arrive après la première paie.
