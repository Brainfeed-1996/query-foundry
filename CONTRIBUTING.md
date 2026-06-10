# Contributing — Guide de contribution

Merci de contribuer à Query Foundry. Ce document définit les standards et le processus d'ajout de code.

---

## Standards de code

### Rust

- **Formatter** : `cargo fmt --all`
- **Linter** : `cargo clippy --workspace -- -D warnings`
- **Tests** : `cargo test --workspace`
- **Documentation** : chaque module public doit avoir un `///` doc-comment
- **Noms** : français pour les variables métier, anglais pour les types techniques (`LogicalPlan`, `PhysicalOpType`, `ScalarValue`)

### Frontend

- **Linter** : `npm run lint`
- **Format** : `npx prettier --write src/`
- **Composants** : PascalCase, un composant par fichier
- **Types** : interfaces TypeScript strictes

---

## Processus de modification

1. **Ouvrir une issue** décrivant le problème ou la fonctionnalité
2. **Créer une branche** : `feat/...`, `fix/...`, `docs/...`
3. **Implémenter** avec tests unitaires et/ou d'intégration
4. **Vérifier** : `make lint && make test`
5. **Ouvrir une Pull Request** avec :
   - description des changements
   - justification (lien vers l'issue)
   - captures d'écran pour le frontend

---

## Architecture Decision Records (ADRs)

Toute modification architecturale majeure doit être documentée par un ADR.

**Format** : placer un fichier dans `docs/adr/ADR-NNNN-titre.md`

**Template** :

```markdown
# ADR NNNN : Titre

## Contexte
Pourquoi ce choix est-il nécessaire ?

## Décision
Quelle est la décision prise ?

## Conséquences
Quelles sont les implications à court et long terme ?
```

**Exemples de sujets nécessitant un ADR** :
- Changement de modèle d'exécution (iterator → vectorisé)
- Nouveau connecteur de stockage
- Modification du format de sérialisation des plans
- Introduction d'un nouveau sous-système (scheduler, mémoire, etc.)

---

## Workflow Git

- `main` : branche de production, protégée
- `feat/*` : nouvelles fonctionnalités
- `fix/*` : corrections de bugs
- `docs/*` : documentation uniquement

Commits en français, conventionnels : `feat(parser): supporter JOIN gauche`, `fix(execution): bornes incorrectes sur LIMIT`.

---

## Checklist avant merge

- [ ] `cargo clippy --workspace` passe sans warning (ou warnings justifiés)
- [ ] `cargo test --workspace` passe
- [ ] `npm run lint` passe (frontend)
- [ ] Un (ou plusieurs) ADR ajouté(s) si la PR est architecturale
- [ ] Documentation mise à jour (`README.md`, `ARCHITECTURE.md`, `OPERATORS.md`)
