//! L'opérateur en marche : il tourne dans une tâche, pendant qu'un scénario
//! modifie la vitrine et casse ce qu'il a créé.

use futures_util::StreamExt;
use k8s_openapi::api::apps::v1::Deployment;
use kube::api::{DeleteParams, Patch, PatchParams, PostParams};
use kube::runtime::{Controller, watcher};
use kube::{Api, Client, ResourceExt};
use kubernetes::{Contexte, Vitrine, VitrineSpec, erreur, reconcilier};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// Attend qu'une condition devienne vraie, et dit au bout de combien de temps.
async fn attendre<F, Fut>(debut: Instant, quoi: &str, condition: F)
where
    F: Fn() -> Fut,
    Fut: Future<Output = bool>,
{
    let depart = Instant::now();
    while !condition().await {
        assert!(
            depart.elapsed() < Duration::from_secs(120),
            "{quoi} : délai dépassé"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    println!("   [{:>4.0} s] {quoi}", debut.elapsed().as_secs_f64());
}

#[tokio::main]
async fn main() -> Result<(), kube::Error> {
    let client = Client::try_default().await?;
    let vitrines: Api<Vitrine> = Api::namespaced(client.clone(), "boutique");
    let deploiements: Api<Deployment> = Api::namespaced(client.clone(), "boutique");
    let ctx = Arc::new(Contexte {
        client: client.clone(),
        reconciliations: AtomicU32::new(0),
    });

    // L'opérateur : surveille les vitrines, et les Deployments qu'elles possèdent.
    let operateur = Controller::new(vitrines.clone(), watcher::Config::default())
        .owns(deploiements.clone(), watcher::Config::default())
        .run(reconcilier, erreur, ctx.clone())
        .for_each(|_| async {});
    tokio::spawn(operateur);

    let debut = Instant::now();
    let pretes = |n: i32| {
        let vitrines = vitrines.clone();
        move || {
            let vitrines = vitrines.clone();
            async move {
                vitrines
                    .get_opt("vitrine")
                    .await
                    .ok()
                    .flatten()
                    .and_then(|v| v.status)
                    .is_some_and(|s| s.pretes == n)
            }
        }
    };
    let replicas = |n: i32| {
        let deploiements = deploiements.clone();
        move || {
            let deploiements = deploiements.clone();
            async move {
                deploiements
                    .get_opt("vitrine")
                    .await
                    .ok()
                    .flatten()
                    .is_some_and(|d| d.spec.replicas == Some(n))
            }
        }
    };

    println!("-- kubectl apply : une vitrine de 2 répliques");
    vitrines
        .create(
            &PostParams::default(),
            &Vitrine::new(
                "vitrine",
                VitrineSpec {
                    repliques: 2,
                    version: "scratch".into(),
                },
            ),
        )
        .await?;
    attendre(
        debut,
        "Deployment créé, statut de la vitrine : 2 prêtes",
        pretes(2),
    )
    .await;
    let uid = deploiements.get("vitrine").await?.uid().unwrap();

    println!("-- la vitrine passe à 3 répliques");
    let patch = serde_json::json!({ "spec": { "repliques": 3 } });
    vitrines
        .patch("vitrine", &PatchParams::default(), &Patch::Merge(&patch))
        .await?;
    attendre(debut, "statut : 3 prêtes", pretes(3)).await;

    println!("-- quelqu'un ramène le Deployment à 1 réplique, à la main");
    let patch = serde_json::json!({ "spec": { "replicas": 1 } });
    let d = deploiements
        .patch("vitrine", &PatchParams::default(), &Patch::Merge(&patch))
        .await?;
    println!("   réponse du serveur : replicas {:?}", d.spec.replicas);
    attendre(debut, "l'opérateur a remis 3 répliques", replicas(3)).await;

    println!("-- quelqu'un supprime le Deployment");
    deploiements
        .delete("vitrine", &DeleteParams::default())
        .await?;
    let recree = {
        let deploiements = deploiements.clone();
        let uid = uid.clone();
        move || {
            let (deploiements, uid) = (deploiements.clone(), uid.clone());
            async move {
                deploiements
                    .get_opt("vitrine")
                    .await
                    .ok()
                    .flatten()
                    .is_some_and(|d| d.uid() != Some(uid.clone()))
            }
        }
    };
    attendre(debut, "l'opérateur l'a recréé (nouvel uid)", recree).await;
    attendre(debut, "statut : 3 prêtes", pretes(3)).await;

    println!("-- kubectl delete vitrine");
    vitrines.delete("vitrine", &DeleteParams::default()).await?;
    let disparu = || {
        let deploiements = deploiements.clone();
        async move {
            deploiements
                .get_opt("vitrine")
                .await
                .ok()
                .flatten()
                .is_none()
        }
    };
    attendre(
        debut,
        "Deployment supprimé par le ramasse-miettes (ownerReferences)",
        disparu,
    )
    .await;
    println!(
        "-- {} réconciliations en tout",
        ctx.reconciliations.load(Ordering::Relaxed)
    );
    Ok(())
}
