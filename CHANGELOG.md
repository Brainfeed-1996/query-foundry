# Changelog

Toutes les modifications notables de Query Foundry sont documentées dans ce fichier.

Le format est inspiré de [Keep a Changelog](https://keepachangelog.com/fr-FR/) et les versions suivent [Semantic Versioning](https://semver.org/lang/fr/).

---

## [0.1.0] - 2026-06-10

### Ajouté

- Structure du workspace Rust avec 7 crates :
  - `query-foundry-core` : types fondamentaux (`DataType`, `ScalarValue`, `Schema`, `Statistics`)
  - `query-foundry-parser` : lexer + parser SQL analytique
  - `query-foundry-optimizer` : règles de réécriture (prédicat pushdown, fusion de filtres)
  - `query-foundry-execution` : plans physiques et nœuds d'exécution sérialisables
  - `query-foundry-columnar` : `ColumnarBatch` pour traitements vectorisés
  - `query-foundry-benchmarks` : framework de benchmark minimal
  - `query-foundry-server` : API REST avec Axum (`/query`, `/plans/logical`, `/health`)
  - `query-foundry-cli` : outil en ligne de commande
- Modèle de plan logique : `LogicalPlan` avec opérateurs `TableScan`, `Filter`, `Project`, `Aggregate`, `Sort`, `Limit`, `Join`
- Modèle de plan physique : `PhysicalPlan` + `PhysicalPlanner` avec estimation de coût
- Frontend React/TypeScript premium (dark mode) :
  - Éditeur SQL interactif
  - Visualiseur de plans avec React Flow
  - Dashboard de benchmarks avec Recharts
- Documentation complète en français :
  - `README.md` — vue d'ensemble, installation, exemples
  - `ARCHITECTURE.md` — architecture détaillée, diagrammes Mermaid
  - `ROADMAP.md` — feuille de route court/moyen/long terme
  - `TRADEOFFS.md` — compromis architecturaux
  - `PERFORMANCE.md` — benchmarks et分析方法
  - `OPERATORS.md` — catalogue des opérateurs
  - `API.md` — documentation REST
  - `DEPLOYMENT.md` — guide de déploiement
  - `CONTRIBUTING.md` — standards et workflow
- DevOps :
  - `Makefile` avec cibles `dev`, `build`, `test`, `benchmark`, `lint`, `clean`
  - `docker-compose.yml` (backend, frontend, prometheus, grafana)
  - Dockerfiles multi-stage
  - GitHub Actions : CI sur ubuntu + windows, lint, test, build
  - Scripts de génération de données de test

### Notes

- Version initiale. Le moteur est fonctionnel pour un sous-ensemble SQL analytique.
- Le traitement columnar est présenté sous forme expérimentale (`ColumnarBatch`).
- Les benchmarks seront complétés avec des workloads TPC-H-like dans les prochaines versions.
