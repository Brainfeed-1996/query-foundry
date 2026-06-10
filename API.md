# API — Documentation de référence

Ce document décrit l'API HTTP REST de Query Foundry. Le serveur écoute sur le port `8080` par défaut.

---

## Base URL

```
http://localhost:8080
```

---

## Endpoints

### `.health`

Vérifie que le moteur est opérationnel.

**Réponse** :

- `200 OK` — corps : `"ok"`

---

### `POST /query`

Exécute une requête SQL et retourne les plans logique et physique.

**Corps de la requête** (JSON) :

```json
{
  "sql": "SELECT * FROM users WHERE age > 30;"
}
```

**Réponse en cas de succès** (`200 OK`) :

```json
{
  "ok": true,
  "logical_plan": "{ \"op_type\": \"Project\", \"children\": [ ... ] }",
  "physical_plan": "{ \"op_type\": \"Projection\", \"children\": [ ... ] }",
  "error": null
}
```

**Réponse en cas d'erreur** (`400 Bad Request`) :

```json
{
  "ok": false,
  "logical_plan": null,
  "physical_plan": null,
  "error": "Erreur de parsing: mot-clé inattendu 'FROMJ'"
}
```

---

### `GET /plans/logical`

Retourne une liste de plans logiques pré-calculés (démonstration).

**Réponse** (`200 OK`) :

```json
[
  "{ \"op_type\": \"Project\", \"children\": [ ... ] }",
  "{ \"op_type\": \"Aggregate\", \"children\": [ ... ] }"
]
```

---

### `GET /plans/physical`

Retourne une liste de plans physiques pré-calculés (démonstration).

**Réponse** (`200 OK`) :

```json
[]
```

---

### `GET /benchmarks`

Retourne les derniers résultats de benchmarks.

**Réponse** (`200 OK`) :

```json
[]
```

---

## Exemples avec `curl`

```bash
# Vérifier la santé du service
curl http://localhost:8080/health

# Exécuter une requête
curl -X POST http://localhost:8080/query \
  -H "Content-Type: application/json" \
  -d "{ \"sql\": \"SELECT * FROM users WHERE age > 30;\" }"

# Récupérer les plans logiques de démonstration
curl http://localhost:8080/plans/logical
```

---

## Codes d'erreur

| Code | Signification |
|------|---------------|
| `200` | Succès |
| `400` | Requête mal formée (erreur de parsing SQL) |
| `500` | Erreur interne du moteur |
