# Opérateurs — Catalogue complet

Ce document détaille l'ensemble des opérateurs logiques et physiques supportés par Query Foundry, leurs contrats, leurs complexités algorithmiques et leurs cas d'usage typiques.

---

## Partie 1 — Opérateurs logiques (`LogicalOpType`)

Les opérateurs logiques expriment l'intention sémantique de la requête. Ils sont indépendants de toute considération d'implémentation.

| Opérateur | Description | Schéma en sortie | Statistiques |
|-----------|-------------|------------------|--------------|
| `TableScan` | Lecture d'une table source | Schéma de la table | `row_count = total_lignes` |
| `Filter` | Sélection par prédicat booléen | Schéma inchangé | `row_count ≈ input * sélectivité` |
| `Project` | Projection / renommage de colonnes | Schéma projeté | `row_count = input` |
| `Aggregate` | Agrégation GROUP BY + fonctions | Clés d'agrégation + colonnes calculées | `row_count ≈ cardinality(grouper)` |
| `Sort` | Tri selon une liste d'expressions | Schéma inchangé | `row_count = input` |
| `Limit` | Plafonnement du nombre de lignes | Schéma inchangé | `row_count = min(input, N)` |
| `Join` | Jointure selon une condition | Schéma concaténé des deux enfants | `row_count ≈ sqrt(left * right)` (naïf) |

### Contrats

Chaque `LogicalPlan` transporte :
- `op_type` : variante de l'opérateur
- `schema` : schéma de sortie, déduit de l'opérateur et de ses enfants
- `statistics` : estimation de `row_count`, `distinct_count`, `min/max` par colonne
- `children` : opérateurs sources (généralement un seul, sauf pour `Join`)

---

## Partie 2 — Opérateurs physiques (`PhysicalOpType`)

Les opérateurs physiques représentent les décisions d'implémentation prises par le `PhysicalPlanner`.

| Opérateur physique | Opérateur logique source | Algorithme | Coût estimé |
|--------------------|--------------------------|------------|-------------|
| `TableScan` | `TableScan` | Lecture séquentielle | `1.0` |
| `Filter` | `Filter` | Évaluation row-at-a-time du prédicat | `2.0 × coût_enfant` |
| `Projection` | `Project` | Mapping de colonnes | `1.1 × coût_enfant` |
| `HashAggregate` | `Aggregate` | Hachage en mémoire sur clés de groupe | `3.0 × coût_enfant` |
| `Sort` | `Sort` | Tri externe si nécessaire | `4.5 × coût_enfant` |
| `SortMergeJoin` | `Join` | Tri préalable des deux entrants, fusion | `4.0 × (left + right)` |
| `Limit` | `Limit` | Court-circuit d'itérateur | `1.2 × coût_enfant` |

### Complexités

| Opérateur | Temps | Mémoire | Remarques |
|-----------|-------|---------|-----------|
| `TableScan` | O(N) | O(1) | I/O dominant |
| `Filter` | O(N) | O(1) | Sélectivité dépend du prédicat |
| `Projection` | O(N) | O(1) | Renommage sans copie |
| `HashAggregate` | O(N) | O(G) | G = cardinalité du GROUP BY |
| `Sort` | O(N log N) | O(N) | Peut spill sur disque |
| `SortMergeJoin` | O(N log N) | O(N) | Besoin de tri préalable |

---

## Partie 3 — Cas d'usage et exemples

### Scan + Filter

```sql
SELECT * FROM users WHERE age > 30;
```

Plan logique :
```
Project(*) → Filter(age > 30) → TableScan(users)
```

Plan physique :
```
Projection → Filter → TableScan
```

### Agrégation GROUP BY

```sql
SELECT department, COUNT(*) FROM employees GROUP BY department;
```

Plan logique : `Project` → `Aggregate(GROUP BY department)` → `TableScan(employees)`

Plan physique : `Projection` → `HashAggregate` → `TableScan`

### Jointure

```sql
SELECT u.name, o.total FROM users u JOIN orders o ON u.id = o.user_id;
```

Plan physique : `SortMergeJoin(id)` → `TableScan(users)` + `TableScan(orders)`

---

## Partie 4 — Extensibilité

Pour ajouter un opérateur :

1. Ajouter la variante dans `LogicalOpType` et `PhysicalOpType`
2. Implémenter la logique de planification dans `PhysicalPlanner::create_physical_plan`
3. Ajouter les méthodes de sérialisation dans `ExecNode`
4. Mettre à jour ce catalogue
