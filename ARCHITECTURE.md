# Architecture Query Foundry

## Vue d'ensemble

Query Foundry est un moteur de requêtes analytiques modulaire implémentant les concepts fondamentaux des SGBD modernes (Volcano, columnar, CBO) dans une architecture claire et pédagogique. L'architecture suit le paradigme **enregistrement de requête** (record-oriented) et **planification séparée** (logical/physical) pour une extensibilité maximale.

## Sous-systèmes

### 1. Parser (`query-foundry-parser`)

Le parser est une combinaison **Lexer + Pratt Parser** optimisée pour un sous-ensemble SQL analytique:

- **Tokenizer**: transforme le texte SQL en tokens (`Token` enum) avec support des keywords analytiques (SELECT, FROM, WHERE, GROUP BY, ORDER BY, LIMIT)
- **Parser**: construit directement un `LogicalPlan` arborescent sans passer par un AST intermédiaire (optimisation pour la clarté)

```mermaid
flowchart LR
    A[SQL Text] --> B[Lexer]
    B --> C[Tokens]
    C --> D[Pratt Parser]
    D --> E[LogicalPlan]
```

### 2. Logical Plan (`query-foundry-core`)

Le plan logique représente la requête sous forme d'arbre orienté où chaque nœud est un opérateur logique. Il encode la sémantique de la requête indépendamment de toute considération d'implémentation.

**Types d'opérateurs logiques**:
- `TableScan`: lecture de table source
- `Filter`: prédicat de sélection
- `Project`: projection de colonnes
- `Aggregate`: fonctions d'agrégation
- `Sort`: tri des résultats
- `Limit`: plafonnement
- `Join`: jointure (inner, left, right)

### 3. Optimizer (`query-foundry-optimizer`)

L'optimiseur applique des **règles de réécriture** et du **cost-based optimization (CBO)** naïf:

- **Predicate pushdown**: déplacement des filtres vers les sources
- **Projection elimination**: suppression des colonnes inutilisées
- **Constant folding**: évaluation des expressions constantes
- **Filter fusion**: combinaison des prédicats adjacents
- **Limit pushdown**: propagations des limites vers les sources

### 4. Physical Plan (`query-foundry-execution`)

Le plan physique matérialise les décisions d'implémentation:

```mermaid
flowchart LR
    A[LogicalOpType::TableScan] --> B[PhysicalOpType::TableScan]
    A --> C[SeqScan avec filtrage]
    D[LogicalOpType::Join] --> E[PhysicalOpType::HashJoin<br/>ou SortMergeJoin]
    F[LogicalOpType::Aggregate] --> G[PhysicalOpType::HashAggregate]
```

**Mapping logique → physique**:
| LogicalOp | PhysicalOp | Stratégie |
|-----------|------------|-----------|
| TableScan | TableScan | Lecture séquentielle |
| Filter | Filter | Sélection row-at-a-time |
| Project | Projection | Mapping de colonnes |
| Aggregate | HashAggregate | Hachage en mémoire |
| Sort | Sort | Tri top-N ou complète |
| Join | HashJoin/SortMergeJoin | Selon cardinalité |

### 5. Executor (`query-foundry-execution`)

Implémente le **modèle Volcano Iterator** (pull-based, row-at-a-time):

```mermaid
classDiagram
    class ExecutionContext {
        +schema: Schema
        +runtime_stats: RuntimeStats
    }
    class ExecutionNode {
        +execute() Iterator~Record~
        +open()
        +close()
    }
    class Iterator {
        <<trait>>
        +next() Option~Record~
    }
    ExecutionNode --> Iterator : implements
```

### 6. Columnar (`query-foundry-columnar`)

Module expérimental pour le traitement **column-oriented** avec:

- Batchs Arrow-compatibles (`ColumnarBatch`)
- Agrégations vectorisées
- Compression intégrée

## Flux de données détaillé

```mermaid
flowchart TD
    SQL[SQL Text] --> TK[Tokens]
    TK --> LP[LogicalPlan]
    LP --> OPT[Optimizer<br/>rules + stats]
    OPT --> PP[PhysicalPlan]
    PP --> EX[Executor<br/>Volcano Iterator]
    EX --> RS[ResultSet]

    style LP fill:#6366f1,color:#fff
    style PP fill:#10b981,color:#fff
    style EX fill:#f59e0b,color:#fff
```

### Protocol de communication entre couches

```mermaid
sequenceDiagram
    participant Client
    participant Parser
    participant Planner
    participant Optimizer
    participant Executor
    participant Storage

    Client->>Parser: SQL query
    Parser->>Planner: LogicalPlan
    Planner->>Optimizer: Optimized LogicalPlan
    Optimizer->>Executor: PhysicalPlan
    Executor->>Storage: Row batches
    Storage-->>Executor: Row data
    Executor-->>Client: ResultSet stream
```

## Architecture globale

```mermaid
graph TB
    subgraph "API Layer"
        API[REST API<br/>Axum]
    end

    subgraph "Planning Layer"
        PARSER[Parser<br/>Pratt]
        LPLAN[Logical Plan<br/>Arbre AST]
        OPT[Optimizer<br/>Rules + CBO]
        PPLAN[Physical Plan<br/>Algorithmes]
    end

    subgraph "Execution Layer"
        EXEC[Executor<br/>Volcano Iterator]
        COL[Columnar<br/>Vectorisé<br/>expérimental]
    end

    subgraph "Storage Layer"
        MEM[Memory<br/>Row store]
        PAR[Parquet<br/>via parquet2]
    end

    API --> PARSER
    PARSER --> LPLAN
    LPLAN --> OPT
    OPT --> PPLAN
    PPLAN --> EXEC
    PPLAN -.-> COL
    EXEC --> MEM
    EXEC --> PAR

    style PARSER fill:#8b5cf6
    style OPT fill:#06b6d4
    style EXEC fill:#f59e0b
    style COL fill:#8b5cf6,stroke-dasharray: 5 5
```

## Justifications d'architecture

### Pourquoi le modèle Volcano Iterator?

Le modèle Volcano (pull-based, row-at-a-time) offre:

1. **Simplicité de mise en œuvre**: chaque opérateur implémente un seul trait `next()`
2. **Mémoire prévisible**: pas de buffering excessif, les données passent de bout en bout
3. **Composabilité**: les opérateurs s'emmboîtent naturellement
4. **Facilité de debug**: chaque appel `next()` est traçable et testable

> **Alternative étudiée**: Push-based (LSM-style, Staged) mais rejeté pour la complexité supplémentaire et le besoin de buffering intermédiaire non négligeable.

### Pourquoi la séparation logique/physique?

Cette séparation enable:

1. **Indépendance des algorithmes**: le même plan logique peut avoir plusieurs implémentations physiques
2. **Optimisations transparentes**: les règles d'optimisation travaillent sur une représentation stable
3. **Testabilité**: on peut tester les plans logiques indépendamment de l'exécution
4. **Extensibilité**: ajout de nouveaux algorithmes sans modifier le cœur logique

### Pourquoi columnar en expérimentation?

L'approche phased:

```mermaid
gantt
    title Roadmap Columnar
    dateFormat  YYYY-MM-DD
    section v0.1
    Row-based executor :done, des1, 2024-01-01, 60d
    section v0.2
    Columnar prototype :active, des2, 2024-03-01, 60d
    section v0.5
    Vectorized execution : des3, 2024-05-01, 120d
    section v1.0
    SIMD support : des4, 2024-09-01, 90d
```

**Justifications**:
- Row-based first: validation du pipeline avant complexité SIMD
- Columnar second: gains de performance 2-3x sur workloads analytiques (benchmarks internes)
- Les deux coexistent: columnar pour agrégations, row-based pour jointures hétérogènes

## Schéma des opérateurs physiques

```mermaid
graph TB
    subgraph "Pipeline d'opérateurs physiques"
        direction LR
        SCAN[TableScan<br/>estimated_cost: 1.0] -->|rows| FILT[Filter<br/>cost: ×2]
        FILT --> PROJ[Projection<br/>cost: ×0.1]
        PROJ --> AGG[HashAggregate<br/>cost: ×3]
        AGG --> SORT[Sort<br/>cost: ×4.5]
        SORT --> LIMIT[Limit<br/>cost: ×1.2]
        LIMIT --> OUT[ResultSet]
    end

    style SCAN fill:#e0e0e0
    style FILT fill:#e0e0e0
    style PROJ fill:#e0e0e0
    style AGG fill:#e0e0e0
    style SORT fill:#e0e0e0
    style LIMIT fill:#e0e0e0
```

## Flux Logical → Physical

```mermaid
flowchart LR
    subgraph "Logical Plan"
        L1[TableScan]
        L2[Filter]
        L3[Project]
        L4[Aggregate]
    end

    subgraph "Physical Plan"
        P1[SeqScan]
        P2[Filter]
        P3[Projection]
        P4[HashAggregate]
    end

    L1 --> L2 --> L3 --> L4
    P1 --> P2 --> P3 --> P4

    linkStyle 0 stroke:#6366f1
    linkStyle 1 stroke:#10b981
```