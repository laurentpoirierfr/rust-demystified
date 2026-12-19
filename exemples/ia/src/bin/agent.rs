//! Un agent : le modèle de langage choisit un outil, le programme l'appelle
//! sur le serveur MCP de la boutique, et rend le résultat au modèle, jusqu'à
//! ce qu'il réponde.

use candle_transformers::generation::Sampling;
use ia::{Generateur, tour};
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::transport::TokioChildProcess;
use tokio::process::Command;

#[tokio::main]
async fn main() -> ia::Resultat<()> {
    // Le serveur MCP est un programme à part, lancé comme le ferait un
    // assistant : il lui parle sur son entrée et sa sortie standard.
    let serveur = std::env::current_exe()?.with_file_name("mcp-serveur");
    let client = ().serve(TokioChildProcess::new(Command::new(serveur))?).await?;
    let info = client
        .peer_info()
        .map(|i| {
            i.server_info
                .as_ref()
                .map(|s| s.name.clone())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let outils = client.list_all_tools().await?;
    println!("-- serveur MCP « {info} » lancé, {} outils", outils.len());
    let mut descriptions = Vec::new();
    for o in &outils {
        let lecture = o.annotations.as_ref().and_then(|a| a.read_only_hint) == Some(true);
        let mut schema = (*o.input_schema).clone();
        schema.remove("$schema");
        let champs: Vec<&String> = schema
            .get("properties")
            .and_then(|p| p.as_object())
            .map(|p| p.keys().collect())
            .unwrap_or_default();
        println!(
            "   {:<20} {:<9} {:?}",
            o.name,
            if lecture { "lecture" } else { "écriture" },
            champs
        );
        descriptions.push(serde_json::json!({"type": "function", "function": {
            "name": o.name, "description": o.description, "parameters": schema}}));
    }

    // Les outils sont décrits au modèle dans l'invite, au format qu'il a
    // appris : du JSON entre balises <tools>.
    let lignes: Vec<String> = descriptions.iter().map(|d| d.to_string()).collect();
    let systeme = format!(
        "Tu es l'assistant de la boutique en ligne. Réponds en français, en une phrase. \
         Utilise les outils pour toute information sur les produits.\n\n# Tools\n\n\
         You may call one or more functions to assist with the user query.\n\n\
         You are provided with function signatures within <tools></tools> XML tags:\n<tools>\n{}\n</tools>\n\n\
         For each function call, return a json object with function name and arguments within <tool_call></tool_call> XML tags:\n\
         <tool_call>\n{{\"name\": <function-name>, \"arguments\": <args-json-object>}}\n</tool_call>",
        lignes.join("\n")
    );

    let mut g = Generateur::charger().await?;
    for question in [
        "Quel est le prix du moulin à café CAF-0042, et combien en reste-t-il ?",
        "Réserve 3 moulins CAF-0042.",
        "Réserve 5 théières THE-0007.",
    ] {
        println!("-- « {question} »");
        let mut conversation = tour("system", &systeme) + &tour("user", question);
        for _ in 0..4 {
            let r = g.generer(
                &(conversation.clone() + "<|im_start|>assistant\n"),
                200,
                Sampling::ArgMax,
                0,
            )?;
            let texte = r.texte.trim().to_string();
            conversation += &tour("assistant", &texte);
            let Some(appel) = texte
                .split("<tool_call>")
                .nth(1)
                .and_then(|s| s.split("</tool_call>").next())
            else {
                // Une réponse sur plusieurs lignes tient ici sur une seule.
                let texte: Vec<&str> = texte
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect();
                println!("   réponse : {}", texte.join(" "));
                break;
            };
            let appel: serde_json::Value = serde_json::from_str(appel.trim())?;
            let nom = appel["name"].as_str().unwrap_or_default().to_string();
            let arguments = appel["arguments"].as_object().cloned().unwrap_or_default();
            println!(
                "   le modèle appelle {nom} {}",
                serde_json::Value::Object(arguments.clone())
            );
            let resultat = client
                .call_tool(CallToolRequestParams::new(nom).with_arguments(arguments))
                .await?;
            let contenu: Vec<String> = resultat
                .content
                .iter()
                .filter_map(|c| c.as_text().map(|t| t.text.clone()))
                .collect();
            let contenu = contenu.join("\n");
            let erreur = if resultat.is_error == Some(true) {
                " (erreur)"
            } else {
                ""
            };
            println!("   le serveur répond{erreur} : {contenu}");
            conversation += &tour(
                "user",
                &format!("<tool_response>\n{contenu}\n</tool_response>"),
            );
        }
    }
    client.cancel().await?;
    Ok(())
}
