//! Le serveur MCP de la boutique, sur l'entrée et la sortie standard : un
//! assistant le lance, et lui parle en JSON-RPC, une ligne par message.

use ia::Boutique;
use rmcp::ServiceExt;

#[tokio::main]
async fn main() -> ia::Resultat<()> {
    let serveur = Boutique::default().serve(rmcp::transport::stdio()).await?;
    serveur.waiting().await?;
    Ok(())
}
