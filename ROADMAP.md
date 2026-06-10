# Roadmap — Query Foundry

Cette roadmap est structurée par horizon temporel (court, moyen, long terme) et par axe technique. Chaque item contient : justification, critères de succès mesurables, et dépendances.

---

## Légende

- **Faisabilité** : `T-shirt size` (XS < 1j / S 1-3j / M 3-7j / L 1-2sem / XL > 2sem)
- **Priorité** : `P0` bloquant / `P1` important / `P2` amélioration
- **Risque** : `Low` / `Medium` / `High`

---

## Axes transversaux

| Axe | Description | Responsable | Livraison cible |
|------|-------------|-------------|-----------------|
| Performance | Mesures, benchmarks, profiling | Core | Continue |
| Docs | Documentation technique, ADRs, exemples | Docs | Continue |
| DX | Tooling, tests, CI/CD, debugging | Platform | Continue |
| Sécurité | Sandboxing, validation, auth | Platform | v0.5 |

---

## Court terme — `v0.2.x` (Q3 2026)

Objectif : rendre le moteur **démoable et benchmarkable** avec un sous-ensemble SQL analytique fiable.

### 1. Parser SQL complet (P0, M, Risque: Low)

**Justification** : Le parser actuel ne couvre qu’un sous-ensemble minimal. Il faut supporter les cas d’usage analytiques courants avant d’ajouter de la valeur.

**Scope** :
- `SELECT [DISTINCT] expr [, expr...]`
- `FROM table [AS alias]`
- `WHERE condition` (AND/OR, comparaisons, IS NULL, BETWEEN, LIKE basique)
- `GROUP BY expr [, expr...]` + `HAVING`
- `ORDER BY expr [ASC|DESC] [, expr...]`
- `LIMIT n` / `OFFSET n`
- `JOIN table [INNER|LEFT|RIGHT] ON condition`
- Sous-requêtes scalaires dans SELECT/WHERE

**Critères de succès** :
- TPC-H Q1, Q3, Q5 (version simplifiée) parseables et exécutables
- Couverture de tests > 90% sur le parser
- Erreurs de parsing explicites avec position (ligne:colonne)

**Dépendances** : Aucune

### 2. Support des types et castings (P0, S, Risque: Low)

**Justification** : Nécessaire pour les calculs d’agrégation et les comparaisons typées.

**Scope** :
- Casts explicites `CAST(expr AS type)`
- Coercition implicite pour les opérateurs arithmétiques
- Support `DATE`, `TIMESTAMP`, `DECIMAL(p,s)`

**Critères de succès** : `SELECT CAST('2024-01-01' AS DATE)` parse et planifie.

### 3. Fonctions d’agrégation complètes (P0, M, Risque: Low)

**Justification** : C’est le cœur des requêtes analytiques.

**Scope** :
- `COUNT(*)`, `COUNT(expr)`, `COUNT(DISTINCT expr)`
- `SUM`, `AVG`, `MIN`, `MAX`
- Agrégation multiple dans la même clause GROUP BY

**Critères de succès** :
- `SELECT dept, COUNT(*), AVG(salary) FROM emp GROUP BY dept` fonctionne
- `COUNT(DISTINCT)` testé sur 1M lignes

### 4. Optimiseur : prédicat pushdown robuste (P1, M, Risque: Medium)

**Justification** : Principal levier de performance pour les workloads analytics.

**Scope** :
- Pushdown à travers `Filter → TableScan`
- Pushdown à travers `Filter → Filter` (réécriture de prédicats)
- Pushdown partiel (séparation conjonction/disjonction)
- Statistiques : sélectivité estimée par histogramme simple

**Critères de succès** :
- Réduction de 30-50% du temps d’exécution sur `SELECT * FROM t WHERE x > 100 AND y < 50`
- Plan physique avec prédicat injecté dans le nœud `TableScan`

**Dépendances** : Statistiques de colonnes dans le catalogue

### 5. Index B-tree en mémoire (P1, L, Risque: Medium)

**Justification** : Nécessaire pour les requêtes `WHERE pk = value` et les joins d’égalité sur colonnes indexées.

**Scope** :
- B-tree in-memory trié par clé
- IndexScan comme alternative au SeqScan
- Choix automatique via le cost-based optimizer

**Critères de succès** :
- Latence lookup point < 1µs
- IndexScan choisi quand sélectivité < 5%

### 6. Window Functions basiques (P2, M, Risque: High)

**Justification** : Demandé par les analytics (classements, running totals).

**Scope** (v0.2) :
- `ROW_NUMBER()`, `RANK()`, `DENSE_RANK()`
- `LAG()`, `LEAD()`
- `SUM() OVER (PARTITION BY ... ORDER BY ...)`

**Critères de succès** : `SELECT name, SUM(amount) OVER (PARTITION BY month ORDER BY day) FROM sales` exécutable

---

## Moyen terme — `v0.5.x` (Q1 2027)

Objectif : performance 10-100x supérieure grâce au vectorized execution, expériences de distribution et observabilité mature.

### 7. Exécution vectorisée (P0, XL, Risque: High)

**Justification** : Les benchmarks montrent un gap 2-3x entre row-based et vectorisé. C’est le principal levier de performance.

**Scope** :
- `ColumnarBatch` comme Format Intermédiaire d’Exécution
- VectorizedFilter, VectorizedProject, VectorizedHashAggregate
- Modèle hybride : row-based pour joins complexes, vectorisé pour scan+agg
- Batches de 4096 rows avec pré-allocation

**Critères de succès** :
- Scan 1M rows, aggregation : < 10ms (vs 67ms row-based actuel)
- Cohabitation row-based + vectorisé dans le même plan
- Benchmarks automatisés avec comparaison baseline

**Dépendances** : `ColumnarBatch` stable, mémoire tampon recyclée

### 8. SIMD et optimisations CPU (P1, L, Risque: Medium)

**Justification** : Exploiter le matériel moderne (AVX2, AVX-512) pour le filtrage et l’agrégation.

**Scope** :
- Filtres bitmap vectorisés (SIMD)
- Aggregation : SUM/AVG avec registres SIMD
- Scatter-gather sur structs de données

**Critères de succès** :
- Filtre 10M rows : speedup 1.5-2x vs scalar
- AVX2 détecté et utilisé quand disponible, fallback SSE2/NEON

### 9. Parquet pushdown (P0, L, Risque: Medium)

**Justification** : Réduire l’I/O de 90%+ sur les workloads columnar.

**Scope** :
- Lecture des métadonnées Parquet (row group, column index)
- Pushdown de prédicats au niveau row group
- Lecture à la colonne (column reader)

**Critères de succès** :
- Fichier Parquet 1GB, requête filtrante : < 100MB lu
- Intégration avec `parquet2` crate

### 10. Distributed query executor (P2, XL, Risque: High)

**Justification** : Permettre le scale-out horizontal.

**Scope** (MVP) :
- Sharding cross-node par table
- Parallel aggregation distribuée
- Coordinator / Worker architecture
- gRPC inter-node

**Critères de succès** :
- TPC-H SF-10 exécuté sur 3 nœuds avec speedup > 2x vs 1 nœud
- Fault tolerance : un worker crash ne tue pas la query

**Dépendances** : Module réseau, protocole de shuffle

### 11. Spill-to-disk pour agrégations (P1, M, Risque: Medium)

**Justification** : Gérer les agrégations qui dépassent la mémoire RAM (GROUP BY sur cardinalité élevée).

**Scope** :
- External merge sort pour les données spillées
- Limite de mémoire configurable par opérateur
-tmp files dans `/tmp` ou mémoire mappée

**Critères de succès** :
- GROUP BY sur 100M rows avec 1GB de RAM disponible : pas d’OOM
- Performance dégradée < 2x vs tout-en-mémoire

### 12. Observabilité avancée (P1, M, Risque: Low)

**Justification** : Nécessaire pour le debugging et l’optimisation en production.

**Scope** :
- Tracing distribué (OpenTelemetry)
- Profiling CPU par opérateur (valgrind/callgrind compatible)
- EXPLAIN ANALYZE JSON enrichi (temps réel, mémoire, I/O)
- Dashboard Grafana sidebar

**Critères de succès** :
- Flame graph générable pour chaque requête
- Métriques Prometheus : latence p50/p95/p99, throughput, erreurs

---

## Long terme — `v1.0+` (2027+)

Objectif : production-ready sur des workloads réels, transactions ACID, écosystème complet.

### 13. Transactions ACID et MVCC (P0, XL, Risque: High)

**Justification** : Nécessaire pour la cohérence en écriture et les upserts.

**Scope** :
- Snapshot Isolation (MVCC)
- Commit log Write-Ahead (WAL)
- Rollback et recovery

**Critères de succès** :
- Test ACID 100% passing (transactions concurrentes)
- Recovery après crash < 30s

### 14. Connector externe PostgreSQL (P1, L, Risque: Medium)

**Justification** : Interopérabilité avec les écosystèmes existants.

**Scope** :
- Foreign Data Wrapper (FDW) simplifié
- Déduplication de données avec cache
- Pushdown de prédicats sur colonnes indexées PG

**Critères de succès** :
- `SELECT * FROM pg_table WHERE id = 42` rapide (index scan)
- Latence < 2ms par requête distante

### 15. Cost-based optimizer avec calibration auto (P0, XL, Risque: High)

**Justification** : L’optimiseur actuel est naïf. Un CBO calibre les coûts sur le matériel réel.

**Scope** :
- Modèle de coût paramétrable (CPU, I/O, mémoire)
- Calibration automatique au démarrage (benchmark micro)
- Cardinality estimation avec histograms (Equi-depth)
- Join reordering (DP, greedy)

**Critères de succès** :
- Plan choisi optimal dans 95% des cas sur TPC-H SF-10
- Régressions de performance < 5% sur workload fixé

### 16. Vectorized execution complet (P0, XL, Risque: High)

**Justification** : Pousser la vectorisation au-delà des scans/agrégations.

**Scope** :
- VectorizedHashJoin (hybrid hash + probe vectorisé)
- VectorizedSort (radix sort, top-N)
- VectorizedUnion, VectorizedWindow

**Critères de succès** :
- Tous les opérateurs du TPC-H SF-10 vectorisés
- Throughput > 1M rows/s en agrégation simple

### 17. Serverless cold start < 50ms (P2, L, Risque: Medium)

**Justification** : Compétitivité sur les workloads intermittents (BI, alerting).

**Scope** :
- Image Docker < 50MB (distroless, multi-stage)
- Lazy initialization du runtime
- Connection pooling pré-warm

**Critères de succès** : `docker run` → `/health` = 200 en < 50ms

---

## Backlog / Idées exploratoires

| Item | Intérêt |
|------|---------|
| Materialized Views incrémentales | Refresh rapide sur données temps-réel |
| Approximate Query Processing (AQP) | Sampling, HyperLogLog pour cardinality estimée |
| UDFs en Rust (plugins) | Extensibilité métier zéro-copie |
| Spatial index (R-tree) | Requêtes géospatiales |
| Arrow Flight gRPC | Transport haute performance entre nœuds |

---

## Matrice de dépendances

```
v0.2.x
├── Parser SQL complet
│   └── Fonctions d'agrégation
│       └── Optimiseur : prédicat pushdown robuste
│           └── Index B-tree
├── Window Functions
└── Spill-to-disk

v0.5.x
├── Parquet pushdown
│   └── Vectorized execution
│       └── SIMD optimizations
├── Distributed executor
│   └── Cost-based optimizer (calibration)
└── Observabilité avancée

v1.0+
├── Transactions ACID / MVCC
├── Vectorized execution complet
├── Connector PostgreSQL
└── Serverless cold start
```

---

## Critères de succès globaux

- **Performance** : TPC-H SF-10 exécuté en < 500ms (vectorisé) sur hardware grand public
- **Fiabilité** : 99.9% des requêtes analytiques standards passent sans crash
- **DX** : `cargo test --workspace` passe en < 2min, build release < 30s
- **Docs** : Chaque crate publique a une doc rustdoc + exemple exécutable
- **Communauté** : README suffit pour commencer à contribuer en < 10min

---

*Dernière mise à jour : 2026-06-10*
