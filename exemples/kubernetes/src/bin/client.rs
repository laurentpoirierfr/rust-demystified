//! Le client Kubernetes : lire, créer, et la concurrence optimiste.

use k8s_openapi::api::core::v1::{ConfigMap, Namespace, Node};
use kube::api::{DeleteParams, ListParams, ObjectMeta, Patch, PatchParams, PostParams};
use kube::{Api, Client, ResourceExt};
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<(), kube::Error> {
    // KUBECONFIG, ou le compte de service quand le programme tourne dans un pod.
    let client = Client::try_default().await?;
    let version = client.apiserver_version().await?;
    println!(
        "-- serveur d'API : Kubernetes {}.{}",
        version.major, version.minor
    );
    for n in Api::<Node>::all(client.clone())
        .list(&ListParams::default())
        .await?
    {
        let info = n.status.and_then(|s| s.node_info).unwrap();
        println!(
            "   nœud {} : {}, {}",
            n.metadata.name.unwrap(),
            info.os_image,
            info.container_runtime_version
        );
    }

    let espaces: Api<Namespace> = Api::all(client.clone());
    let espace = Namespace {
        metadata: ObjectMeta {
            name: Some("boutique".into()),
            ..Default::default()
        },
        ..Default::default()
    };
    let _ = espaces.create(&PostParams::default(), &espace).await;
    let configs: Api<ConfigMap> = Api::namespaced(client.clone(), "boutique");
    // Le nom sous lequel le serveur enregistre nos écritures.
    let console = PostParams {
        field_manager: Some("console-admin".into()),
        ..Default::default()
    };
    let _ = configs.delete("promotions", &DeleteParams::default()).await;
    let config = ConfigMap {
        metadata: ObjectMeta {
            name: Some("promotions".into()),
            ..Default::default()
        },
        data: Some(BTreeMap::from([("remise".into(), "10".into())])),
        ..Default::default()
    };
    let cree = configs.create(&console, &config).await?;
    println!(
        "-- ConfigMap boutique/promotions créée, resourceVersion {}",
        cree.resource_version().unwrap()
    );

    println!("-- deux administrateurs lisent la même version, puis la remplacent");
    let mut alice = configs.get("promotions").await?;
    let mut bruno = configs.get("promotions").await?;
    alice
        .data
        .as_mut()
        .unwrap()
        .insert("remise".into(), "15".into());
    bruno
        .data
        .as_mut()
        .unwrap()
        .insert("remise".into(), "20".into());
    for (nom, version) in [("alice", alice), ("bruno", bruno)] {
        let lue = version.resource_version().unwrap();
        match configs.replace("promotions", &console, &version).await {
            Ok(c) => println!(
                "   {nom} (lu en {lue}) : accepté, nouvelle version {}",
                c.resource_version().unwrap()
            ),
            Err(kube::Error::Api(e)) => println!(
                "   {nom} (lu en {lue}) : refusé, {} {} : {}",
                e.code, e.reason, e.message
            ),
            Err(e) => return Err(e),
        }
    }

    println!("-- application côté serveur : chaque gestionnaire possède ses champs");
    let patch = serde_json::json!({ "apiVersion": "v1", "kind": "ConfigMap", "data": { "livraison": "offerte" } });
    configs
        .patch(
            "promotions",
            &PatchParams::apply("equipe-logistique"),
            &Patch::Apply(&patch),
        )
        .await?;
    let patch =
        serde_json::json!({ "apiVersion": "v1", "kind": "ConfigMap", "data": { "remise": "25" } });
    match configs
        .patch(
            "promotions",
            &PatchParams::apply("equipe-marketing"),
            &Patch::Apply(&patch),
        )
        .await
    {
        Ok(_) => println!("   equipe-marketing : remise modifiée"),
        Err(kube::Error::Api(e)) => println!(
            "   equipe-marketing veut remise=25 : refusé, {} {} :\n     {}",
            e.code, e.reason, e.message
        ),
        Err(e) => return Err(e),
    }
    let c = configs.get("promotions").await?;
    println!("   données : {:?}", c.data.unwrap());
    for champ in c.metadata.managed_fields.unwrap() {
        let champs = champ
            .fields_v1
            .map(|f| {
                f.0["f:data"].as_object().map(|o| {
                    o.keys()
                        .filter(|k| k.starts_with("f:"))
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                })
            })
            .unwrap_or_default();
        println!(
            "   gestionnaire {:<18} {:<7} {}",
            champ.manager.unwrap(),
            champ.operation.unwrap(),
            champs.unwrap_or_default()
        );
    }
    Ok(())
}
