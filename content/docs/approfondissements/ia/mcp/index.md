---
title: "V.16.3 Un serveur MCP"
weight: 3
---

# V.16.3 Un serveur MCP

## Donner des outils au modèle

Le modèle ne connaît pas le prix du moulin ; la base de la boutique, si.
Plutôt que de recopier le catalogue dans chaque question, on décrit au
modèle des **outils** (un nom, une description, un schéma JSON des
arguments). Quand il en a besoin, il ne répond pas : il écrit un appel.
Le programme exécute l'appel, rend le résultat, et le modèle répond avec.

**MCP** (Model Context Protocol) normalise cet échange : un **serveur**
expose ses outils, un **client** (l'assistant d'un éditeur de code, une
application de bureau, ou un agent maison) les découvre et les appelle,
en JSON-RPC, sur l'entrée et la sortie standard d'un programme ou en
HTTP. Un serveur écrit une fois sert tous les clients compatibles.

## Le serveur de la boutique

La crate **rmcp** est le SDK officiel du protocole en Rust. Un outil est
une méthode annotée ; ses arguments, une structure dont le schéma JSON est
généré, commentaires compris ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ia/src/lib.rs)) :

```rust
#[tool_router]
impl Boutique {
    #[tool(
        description = "Donne le nom, le prix en centimes et le stock d'un produit.",
        annotations(read_only_hint = true)
    )]
    fn consulter_produit(
        &self,
        Parameters(d): Parameters<DemandeProduit>,
    ) -> Result<CallToolResult, ErrorData> {
        let produits = self.produits.lock().unwrap();
        match produits.iter().find(|p| p.reference == d.reference) {
            Some(p) => Ok(CallToolResult::success(vec![ContentBlock::json(p)?])),
            None => erreur(format!("référence inconnue : {}", d.reference)),
        }
    }
```

L'annotation `read_only_hint` dit au client que l'outil ne modifie rien :
un assistant peut l'appeler sans demander de confirmation, et demander
avant d'appeler `reserver`, qui modifie le stock. Le programme
([`src/bin/mcp-serveur.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ia/src/bin/mcp-serveur.rs)) tient en une
ligne utile :

```rust
    let serveur = Boutique::default().serve(rmcp::transport::stdio()).await?;
```

Le protocole n'a rien de magique : des lignes de JSON. Sortie du script
[`demo.sh`](../modele/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- mcp-serveur, à la main : une requête JSON-RPC par ligne
   ← {"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"boutique","version":"0.1.0"},"instructions":"Le catalogue et le stock de la boutique en ligne."}}
   ← {"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"failed to deserialize parameters: missing field `reference`"}],"isError":true}}
   ← {"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"reference\":\"THE-0007\",\"nom\":\"Théière en fonte\",\"description\":\"Fonte émaillée, 0,8 litre, infuseur amovible.\",\"prix_centimes\":4590,\"stock\":2}"}],"isError":false}}
```

Trois détails. La version du protocole est négociée à l'initialisation.
Un argument mal nommé (`ref` au lieu de `reference`) n'est pas une
panne : c'est un résultat marqué `isError`, que le modèle lira pour se
corriger. Et la réponse 3 arrive avant la 2 : le serveur traite les
requêtes en parallèle, et le client les rapproche par leur `id` (l'ordre
change d'un passage à l'autre).

## L'agent

L'agent ([`src/bin/agent.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ia/src/bin/agent.rs)) lance le serveur
comme le ferait un assistant, liste ses outils, les décrit au modèle de la
première page dans le format qu'il a appris, et boucle : générer, et si la
réponse contient un appel, l'exécuter et rendre le résultat.

```rust
    let client = ().serve(TokioChildProcess::new(Command::new(serveur))?).await?;
```

```rust
                .call_tool(CallToolRequestParams::new(nom).with_arguments(arguments))
                .await?;
```

```text
-- serveur MCP « boutique » lancé, 3 outils
   consulter_produit    lecture   ["reference"]
   rechercher_produits  lecture   ["mot"]
   reserver             écriture  ["quantite", "reference"]
-- « Quel est le prix du moulin à café CAF-0042, et combien en reste-t-il ? »
   le modèle appelle consulter_produit {"reference":"CAF-0042"}
   le serveur répond : {"reference":"CAF-0042","nom":"Moulin à café manuel","description":"Meule conique en céramique, corps en hêtre, réglage de la mouture.","prix_centimes":3490,"stock":4}
   réponse : Le moulin à café CAF-0042 a un prix de 3490 centimes. Il reste 4 articles dans le stock.
```

Le même modèle qui inventait « environ 150 € » choisit le bon outil, avec
le bon argument, et répond avec le vrai prix. Il ne sait toujours rien du
catalogue ; il sait quand demander.

```text
-- « Réserve 3 moulins CAF-0042. »
   le modèle appelle reserver {"quantite":3,"reference":"CAF-0042"}
   le serveur répond : 3 CAF-0042 réservés, reste 1
-- « Réserve 5 théières THE-0007. »
   le modèle appelle reserver {"quantite":5,"reference":"THE-0007"}
   le serveur répond (erreur) : stock insuffisant : 5 demandés, 2 en stock
   réponse : Voici les informations : - Vous avez demandé 5 théières THE-0007. - Le stock actuel est suffisant pour répondre à 5 demandes, mais il y a 2 théières en stock. Pour réserver plus de théières, vous pouvez demander plus de demandes ou réserver plus de théières en stock.
```

La dernière réponse est confuse (« le stock est suffisant… mais il y a
2 théières »). Peu importe : **la règle est dans le serveur**. Le modèle a
demandé 5 théières, le code a refusé, le stock n'a pas bougé. Un modèle
plus grand formulerait mieux, mais aucun ne doit être le gardien du stock :

```rust
        if d.quantite == 0 || d.quantite > p.stock {
            return erreur(format!(
                "stock insuffisant : {} demandés, {} en stock",
                d.quantite, p.stock
            ));
        }
```

C'est le principe des chapitres V.1 et V.5 appliqué à un nouveau client :
le modèle est une entrée non fiable, comme un formulaire web, et le
domaine valide tout ce qu'il reçoit.

## Ce qu'il faut retenir du chapitre

- **Un modèle est une boucle** : prédire un jeton, l'ajouter,
  recommencer. candle l'exécute en Rust, sans Python.
- **Sur le processeur, la mémoire est le goulot** : chaque jeton relit
  tous les poids ; 6 jetons par seconde pour 2 Go.
- **Un modèle invente avec assurance** ce qu'il ne sait pas : le prix
  vient de la base, jamais du modèle.
- **Les plongements cherchent par le sens** ; évaluer sur ses propres
  questions, car plus gros n'est pas toujours mieux, et une bonne fiche
  compte plus qu'un bon modèle.
- **MCP donne des outils au modèle** : schémas générés par rmcp,
  annotations de lecture et d'écriture, erreurs lisibles.
- **Les règles restent dans le code** : le modèle propose, le serveur
  valide.
