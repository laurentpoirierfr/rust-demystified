//! Chapitre V.14 : une ressource Kubernetes pour la vitrine de la boutique,
//! et l'opérateur qui la fait exister.

use k8s_openapi::api::apps::v1::{Deployment, DeploymentSpec};
use k8s_openapi::api::core::v1::{
    Container, ContainerPort, HTTPGetAction, PodSpec, PodTemplateSpec, Probe,
};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::LabelSelector;
use k8s_openapi::apimachinery::pkg::util::intstr::IntOrString;
use kube::api::{ObjectMeta, Patch, PatchParams};
use kube::runtime::controller::Action;
use kube::{Api, Client, CustomResource, Resource, ResourceExt};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Ce que l'équipe décrit : combien de répliques, quelle version.
#[derive(CustomResource, Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[kube(
    group = "boutique.exemple",
    version = "v1",
    kind = "Vitrine",
    namespaced,
    status = "VitrineStatus",
    shortname = "vit"
)]
#[kube(printcolumn = r#"{"name":"Prêtes","type":"integer","jsonPath":".status.pretes"}"#)]
pub struct VitrineSpec {
    /// Nombre de répliques du service.
    #[schemars(range(min = 1, max = 10))]
    pub repliques: i32,
    /// Étiquette de l'image localhost/cicd (chapitre V.13).
    pub version: String,
}

/// Ce que l'opérateur constate.
#[derive(Deserialize, Serialize, Clone, Debug, Default, JsonSchema)]
pub struct VitrineStatus {
    pub pretes: i32,
}

/// Le contexte partagé par toutes les réconciliations.
pub struct Contexte {
    pub client: Client,
    pub reconciliations: AtomicU32,
}

const GESTIONNAIRE: &str = "vitrine-operateur";

/// Le Deployment que doit avoir une vitrine.
fn deploiement(v: &Vitrine) -> Deployment {
    let etiquettes = BTreeMap::from([("app".to_string(), v.name_any())]);
    Deployment {
        metadata: ObjectMeta {
            name: Some(v.name_any()),
            // La vitrine possède le Deployment : supprimer l'une supprime l'autre.
            owner_references: Some(vec![v.controller_owner_ref(&()).unwrap()]),
            labels: Some(etiquettes.clone()),
            ..Default::default()
        },
        spec: DeploymentSpec {
            replicas: Some(v.spec.repliques),
            selector: LabelSelector {
                match_labels: Some(etiquettes.clone()),
                ..Default::default()
            },
            template: PodTemplateSpec {
                metadata: Some(ObjectMeta {
                    labels: Some(etiquettes),
                    ..Default::default()
                }),
                spec: Some(PodSpec {
                    containers: vec![Container {
                        name: "vitrine".into(),
                        image: Some(format!("localhost/cicd:{}", v.spec.version)),
                        image_pull_policy: Some("Never".into()),
                        ports: Some(vec![ContainerPort {
                            container_port: 8080,
                            ..Default::default()
                        }]),
                        readiness_probe: Some(Probe {
                            http_get: Some(HTTPGetAction {
                                path: Some("/sante".into()),
                                port: IntOrString::Int(8080),
                                ..Default::default()
                            }),
                            period_seconds: Some(1),
                            ..Default::default()
                        }),
                        ..Default::default()
                    }],
                    ..Default::default()
                }),
            },
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Rapproche le monde réel de ce que décrit la vitrine. Appelée à chaque
/// changement de la vitrine ou de son Deployment, et doit pouvoir l'être
/// autant de fois qu'on veut : elle décrit l'état voulu, elle ne compte rien.
pub async fn reconcilier(v: Arc<Vitrine>, ctx: Arc<Contexte>) -> Result<Action, kube::Error> {
    ctx.reconciliations.fetch_add(1, Ordering::Relaxed);
    let espace = v.namespace().unwrap();
    let deploiements: Api<Deployment> = Api::namespaced(ctx.client.clone(), &espace);
    let applique = PatchParams::apply(GESTIONNAIRE).force();
    let d = deploiements
        .patch(&v.name_any(), &applique, &Patch::Apply(deploiement(&v)))
        .await?;
    let pretes = d.status.and_then(|s| s.ready_replicas).unwrap_or(0);
    let vitrines: Api<Vitrine> = Api::namespaced(ctx.client.clone(), &espace);
    let statut = serde_json::json!({
        "apiVersion": "boutique.exemple/v1",
        "kind": "Vitrine",
        "status": { "pretes": pretes },
    });
    vitrines
        .patch_status(&v.name_any(), &applique, &Patch::Apply(statut))
        .await?;
    Ok(Action::requeue(Duration::from_secs(300)))
}

/// En cas d'erreur, réessayer un peu plus tard.
pub fn erreur(_v: Arc<Vitrine>, _e: &kube::Error, _ctx: Arc<Contexte>) -> Action {
    Action::requeue(Duration::from_secs(2))
}
