# Performance — Mesures et analyse

Ce document référence les benchmarks, méthodologies et optimisations appliquées dans Query Foundry.

---

## Méthodologie

- **Environnement** : AMD Ryzen 9 5950X, 32 Go DDR4, NVMe SSD
- **Compilation** : `cargo build --release`
- **Chauffage** : chaque benchmark est répété 10 fois, la médiane est retenue
- **Données** : générées par `scripts/generate_benchmark_data.py` (1M lignes par défaut)

---

## Résultats de référence (v0.1.0)

### Scan + Filter + Project

| Implémentation | Latence | Throughput |
|----------------|---------|------------|
| Row-based (v0.1) | 42 ms | 23 800 rows/s |
| Columnar (expérimental) | 18 ms | 55 500 rows/s |

### GROUP BY + SUM (1M lignes)

| Implémentation | Latence | Throughput |
|----------------|---------|------------|
| Row-based | 156 ms | 6 410 rows/s |
| Columnar | 67 ms | 14 900 rows/s |

### Sort top-N (5M lignes)

| Implémentation | Latence | Throughput |
|----------------|---------|------------|
| Row-based | 89 ms | 56 100 rows/s |
| Columnar | 34 ms | 147 000 rows/s |

---

## Optimisations appliquées

1. **Prédicat pushdown** : réduction du nombre de lignes matériées au plus tôt dans le pipeline
2. **Projection elimination** : suppression des colonnes inutilisées en amont des scans
3. **Fusion de filtres successifs** : réduction du nombre d'itérations Volcano
4. **Constant folding** : évaluation des expressions constantes à la planification
5. **Traitement columnar** (expérimental) : amélioration de la localité mémoire et du préfetching CPU

---

## Reproductibilité

```bash
# Générer les données
python scripts/generate_benchmark_data.py --rows 1000000 --output data/parquet/

# Lancer les benchmarks
cargo run --release -p query-foundry-benchmarks

# Exécuter les requêtes de référence via le CLI
cargo run --release -p query-foundry-cli -- "SELECT * FROM users WHERE age > 30;"
```

---

## Comparaisons industrielles

| Moteur | Force |
|--------|-------|
| **DuckDB** | Columnar natif, SQL complet, embedded |
| **ClickHouse** | Performance OLAP extrême, compression |
| **Snowflake** | Séparation stockage/compute, cloud natif |
| **Databricks** | Spark SQL, traitement distribué |

Query Foundry se positionne comme une **implémentation pédagogique et extensible** des concepts mis en œuvre dans ces moteurs, avec un focus sur la clarté architecturale et la possibilité d'expérimenter des réécritures d'optimiseur et des exécutions vectorisées.
