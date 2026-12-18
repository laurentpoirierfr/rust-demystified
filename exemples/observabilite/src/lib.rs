//! Chapitre V.7 : observabilité. Ce module installe, pour un service, les
//! traces OpenTelemetry (exportées en OTLP), les journaux JSON reliés aux
//! traces, et les métriques Prometheus.

use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;
use opentelemetry::trace::{TraceContextExt, TracerProvider};
use opentelemetry::{KeyValue, global};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use std::time::Instant;
use tracing::{Instrument, field};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Installe les traces et les journaux d'un service. Le fournisseur rendu doit
/// être arrêté (`shutdown`) avant la fin du programme, pour vider sa file.
pub fn installer(service: &str) -> SdkTracerProvider {
    let point = std::env::var("OTLP").unwrap_or_else(|_| "http://127.0.0.1:4318".into());
    let exportateur = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(format!("{point}/v1/traces"))
        .build()
        .expect("exportateur OTLP");
    let fournisseur = SdkTracerProvider::builder()
        .with_batch_exporter(exportateur)
        .with_resource(
            Resource::builder()
                .with_service_name(service.to_string())
                .with_attribute(KeyValue::new("deployment.environment", "demo"))
                .build(),
        )
        .build();
    global::set_text_map_propagator(TraceContextPropagator::new());
    let traceur = fournisseur.tracer(service.to_string());
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info"))
        .with(tracing_opentelemetry::layer().with_tracer(traceur))
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .flatten_event(true)
                .with_current_span(true)
                .with_span_list(false)
                .with_target(false),
        )
        .init();
    fournisseur
}

/// L'identifiant de la trace courante, en hexadécimal.
pub fn trace_id() -> String {
    tracing::Span::current()
        .context()
        .span()
        .span_context()
        .trace_id()
        .to_string()
}

/// Le middleware de chaque service : un span serveur relié à l'appelant
/// (en-tête `traceparent`), et les métriques RED (débit, erreurs, durée).
pub async fn observer(requete: Request, suivant: Next) -> Response {
    let route = requete
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| "inconnue".into());
    // Une erreur volontaire, pour la démonstration : étiqueter par chemin.
    let etiquette = if std::env::var("ETIQUETTE").as_deref() == Ok("chemin") {
        requete.uri().path().to_string()
    } else {
        route.clone()
    };
    let methode = requete.method().to_string();
    let span = tracing::info_span!(
        "requete",
        otel.name = format!("{methode} {route}"),
        otel.kind = "server",
        http.request.method = %methode,
        http.route = %route,
        http.response.status_code = field::Empty,
        otel.status_code = field::Empty,
        trace_id = field::Empty,
    );
    let parent = global::get_text_map_propagator(|p| {
        p.extract(&opentelemetry_http::HeaderExtractor(requete.headers()))
    });
    let _ = span.set_parent(parent);
    span.record(
        "trace_id",
        span.context().span().span_context().trace_id().to_string(),
    );
    let debut = Instant::now();
    let reponse = suivant.run(requete).instrument(span.clone()).await;
    let statut = reponse.status();
    span.record("http.response.status_code", statut.as_u16());
    if statut.is_server_error() || statut.as_u16() == 404 {
        span.record("otel.status_code", "ERROR");
    }
    let duree = debut.elapsed().as_secs_f64();
    metrics::counter!("http_requetes_total", "route" => etiquette.clone(), "statut" => statut.as_u16().to_string()).increment(1);
    metrics::histogram!("http_duree_secondes", "route" => etiquette).record(duree);
    reponse
}

/// Ajoute l'en-tête `traceparent` du span courant à une requête sortante.
pub fn propager(requete: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    let mut entetes = reqwest::header::HeaderMap::new();
    if std::env::var("PROPAGER").as_deref() != Ok("non") {
        let contexte = tracing::Span::current().context();
        global::get_text_map_propagator(|p| {
            p.inject_context(
                &contexte,
                &mut opentelemetry_http::HeaderInjector(&mut entetes),
            )
        });
    }
    requete.headers(entetes)
}

/// Installe l'enregistreur de métriques et rend de quoi servir /metrics.
pub fn metriques() -> metrics_exporter_prometheus::PrometheusHandle {
    metrics_exporter_prometheus::PrometheusBuilder::new()
        .set_buckets(&[0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0])
        .unwrap()
        .install_recorder()
        .unwrap()
}
