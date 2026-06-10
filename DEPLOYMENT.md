# Déploiement — Guide local et production

Ce document explique comment déployer Query Foundry en local (développement) et en production.

---

## Déploiement local

### Prérequis

- **Docker** 24+ et **Docker Compose** v2+
- **Make** (optionnel, pour les cibles standards)
- **Rust** 1.79+ et **Node.js** 20+ (mode natif)

### Commandes rapides

```bash
# Cloner le dépôt
git clone https://github.com/ton-org/query-foundry.git
cd query-foundry

# Lancer toute la stack (backend + frontend + données de démo)
make dev
```

Services exposés :

- Frontend (visualiseur) : http://localhost:3000
- API / Moteur : http://localhost:8080
- Benchmarks : http://localhost:8080/benchmarks (si implémenté)
- Prometheus : http://localhost:9090
- Grafana : http://localhost:3001

### Arrêter la stack

```bash
make stop      # docker compose down
make clean     # nettoie aussi les volumes et artefacts
```

### Mode natif (sans Docker)

```bash
# Terminal 1 — moteur
make run-server

# Terminal 2 — frontend
cd frontend
npm install
npm run dev
```

---

## Déploiement production

### Variables d'environnement

| Variable | Défaut | Description |
|----------|--------|-------------|
| `RUST_LOG` | `info` | Niveau de log (`trace`, `debug`, `info`, `warn`, `error`) |
| `PORT` | `8080` | Port d'écoute du serveur |
| `WORKERS` | `num_cpus` | Nombre de workers Tokio |
| `BIND_HOST` | `0.0.0.0` | Adresse d'écoute |

### Build Docker

```bash
docker build -t query-foundry-server:latest .
docker run -p 8080:8080 -e RUST_LOG=info query-foundry-server:latest
```

### Scaling

- Horizontal : déployer plusieurs replicas derrière un load-balancer (API stateless)
- Vertical : augmenter `WORKERS` pour tirer parti de tous les cœurs CPU

### Monitoring

- **Métriques** : Prometheus (endpoint `/metrics` à venir)
- **Traces** : Jaeger exporter via `tracing`
- **Logs** : structurés en JSON pour ingestion par ELK/Datadog

### Sauvegarde et données

Query Foundry ne gère pas de persistance par défaut. Les tables sont chargées depuis :
- Fichiers CSV/Parquet placés dans `data/parquet/`
- Connecteurs externes (PostgreSQL, etc.) à venir

---

## Dépannage

| Problème | Solution |
|----------|----------|
| Port 8080 déjà utilisé | Changer `PORT` ou arrêter le process existant |
| Erreur de parsing SQL | Vérifier la syntaxe, se limiter au sous-ensemble supporté |
| Frontend ne charge pas | Vérifier que le backend est démarré sur 8080 |
| Benchmarks lents | Utiliser `--release` et vérifier les données de test |
