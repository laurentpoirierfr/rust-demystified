//! La ressource Vitrine : sa définition générée depuis le type Rust, son
//! installation, et la validation par le serveur d'API.

use k8s_openapi::apiextensions_apiserver::pkg::apis::apiextensions::v1::CustomResourceDefinition;
use kube::api::{DeleteParams, Patch, PatchParams, PostParams};
use kube::runtime::wait::{await_condition, conditions};
use kube::{Api, Client, CustomResourceExt, ResourceExt};
use kubernetes::{Vitrine, VitrineSpec};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), kube::Error> {
    let client = Client::try_default().await?;
    let crd = Vitrine::crd();
    println!("-- CustomResourceDefinition générée par #[derive(CustomResource)]");
    println!(
        "   nom {}, portée {}, nom court {:?}",
        crd.name_any(),
        crd.spec.scope,
        crd.spec.names.short_names.clone().unwrap_or_default()
    );
    let schema = &crd.spec.versions[0]
        .schema
        .as_ref()
        .unwrap()
        .open_api_v3_schema
        .as_ref()
        .unwrap();
    let spec = serde_json::to_value(&schema.properties.as_ref().unwrap()["spec"]).unwrap();
    println!(
        "   schéma de spec : {}",
        serde_json::to_string(&spec).unwrap()
    );

    let crds: Api<CustomResourceDefinition> = Api::all(client.clone());
    crds.patch(
        &crd.name_any(),
        &PatchParams::apply("vitrine-operateur").force(),
        &Patch::Apply(&crd),
    )
    .await?;
    let nom = crd.name_any();
    let etablie = await_condition(crds, &nom, conditions::is_crd_established());
    let _ = tokio::time::timeout(Duration::from_secs(10), etablie).await;
    println!("-- définition installée et établie : l'API /apis/boutique.exemple/v1 existe");

    let vitrines: Api<Vitrine> = Api::namespaced(client, "boutique");
    let _ = vitrines.delete("essai", &DeleteParams::default()).await;
    for (repliques, version) in [(2, "scratch"), (50, "scratch"), (0, "scratch")] {
        let v = Vitrine::new(
            "essai",
            VitrineSpec {
                repliques,
                version: version.into(),
            },
        );
        match vitrines.create(&PostParams::default(), &v).await {
            Ok(_) => {
                println!("   repliques {repliques:>2} : acceptée");
                vitrines.delete("essai", &DeleteParams::default()).await?;
            }
            Err(kube::Error::Api(e)) => println!(
                "   repliques {repliques:>2} : refusée, {} {} : {}",
                e.code, e.reason, e.message
            ),
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
