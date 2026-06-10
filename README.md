# ⚒️ Query Foundry — Moteur de requêtes analytiques

![Made with Rust](https://img.shields.io/badge/Rust-engine-orange)
![Frontend](https://img.shields.io/badge/React_TypeScript-frontend-blue)
![License](https://img.shields.io/badge/License-Apache--2.0-green)

Query Foundry est un moteur de requêtes analytiques Rust qui couvre :
- Parsing SQL analytique et représentation logique des requêtes (AST, plans logiques)
- Planification physique et réécritures d’optimisation
- Exécution par opérateurs physiques (pipelines)
- Traitement columnar / vectorisé
- Visualisation interactive des plans (frontend React)
- Benchmarks reproductibles

---

## 🚀 Démarrage rapide

```bash
# Prérequis
# - Rust 1.70+
# - Node.js 18+
# - Docker & Docker Compose (optionnel)

# Lancer la stack complète
make dev

# Frontend : http://localhost:3000
# Backend API : http://localhost:8080
```

### Sans Docker

```bash
# Backend
cargo run --bin query-foundry-server -- --host 0.0.0.0 --port 8080

# Frontend
cd frontend
npm install
npm run dev
```

---

## 📦 Crate workspace

| Crate | Rôle |
|-------|------|
| `query-foundry-core` | Types, `LogicalPlan`, schémas, `ScalarValue` |
| `query-foundry-parser` | Lexer + parser SQL (sous-ensemble analytique) |
| `query-foundry-optimizer` | Règles de réécriture et optimisation logique |
| `query-foundry-execution` | `PhysicalPlan`, exécution par opérateurs |
| `query-foundry-columnar` | Traitement columnar / vectorisé |
| `query-foundry-benchmarks` | Workloads analytiques et mesures |
| `query-foundry-server` | API HTTP / démo |
| `query-foundry-cli` | Interface ligne de commande |

---

## 🧪 Commandes utiles

```bash
make build    # build release
make test     # tests
make lint     # clippy + fmt
make run      # serveur
make ui       # frontend
```

---

## 🧠 Architecture

- Entrée : SQL texte → tokens → `LogicalPlan`
- Optimisation : réécritures + règles logiques
- Exécution : plans physiques `PhysicalPlan` (opérateurs volcano pull-based)
- Visualisation : frontend React affiche plans logiques et physiques

Voir `ARCHITECTURE.md` pour le détail.

---

## 📜 Licence

Apache-2.0
