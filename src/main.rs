//! ncm-api-rs —— 统一入口
//!
//! 同一份二进制支持两种运行方式：
//! - 本机 / Docker：绑定端口跑常驻 HTTP 服务
//! - Vercel：检测到 `AWS_LAMBDA_RUNTIME_API` 时，改走 `VercelLayer` 桥接成 serverless 函数
//!
//! 说明：Vercel 的 Rust 构建器固定以 `src/main.rs` 为函数入口（路由 `/src/main`），所以入口必须在这里；
//! （路由名 `/src/main`），原先独立的 `api/index.rs` 根本不会被使用。

use ncm_api_rs::config::Config;
use ncm_api_rs::modules;
use ncm_api_rs::server;
use ncm_api_rs::util::request::AppState;
use std::net::SocketAddr;

fn in_lambda() -> bool {
    std::env::var("AWS_LAMBDA_RUNTIME_API").is_ok()
}

#[tokio::main]
async fn main() {
    eprintln!(
        "[boot] mode={} lambda_env={}",
        if in_lambda() { "lambda" } else { "server" },
        std::env::var("AWS_LAMBDA_RUNTIME_API").is_ok()
    );

    if in_lambda() {
        if let Err(err) = run_lambda().await {
            eprintln!("lambda invocation failed: {err}");
            std::process::exit(1);
        }
        return;
    }

    run_server().await;
}

/// 每个请求打一行日志，方便在 Vercel Logs 里看请求到底走到哪一步
async fn log_request(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let started = std::time::Instant::now();
    eprintln!("[req] {method} {path} -> start");
    let res = next.run(req).await;
    eprintln!(
        "[req] {method} {path} <- {} in {}ms",
        res.status(),
        started.elapsed().as_millis()
    );
    res
}

/// serverless 模式：把同一个 Router 交给 Vercel 运行时
async fn run_lambda() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use tower::ServiceBuilder;
    use vercel_runtime::axum::VercelLayer;

    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ncm_api_rs=info,info".into()),
        )
        .with_writer(std::io::stderr)
        .try_init();

    eprintln!(
        "[boot] lambda entry, port={:?}, region={:?}",
        std::env::var("PORT").ok(),
        std::env::var("VERCEL_REGION").ok()
    );

    let state = AppState::new(Config::from_env());
    let router = server::build_router(state).layer(axum::middleware::from_fn(log_request));
    eprintln!("[boot] router ready");

    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(router);

    vercel_runtime::run(app).await?;
    Ok(())
}

/// 常驻模式：监听端口
async fn run_server() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ncm_api_rs=info,tower_http=warn".into()),
        )
        .init();

    let config = Config::from_env();
    let port = config.port;
    let host = config.host.clone();
    let state = AppState::new(config);
    let route_count = modules::registry().len();
    let app = server::build_router(state);

    let addr: SocketAddr = format!("{}:{}", host, port)
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], port)));

    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(err) => {
            tracing::error!("监听 {} 失败: {}", addr, err);
            std::process::exit(1);
        }
    };

    tracing::info!("服务已启动: http://{} （{} 个接口）", addr, route_count);
    println!("ncm-api-rs listening on http://{} ({} routes)", addr, route_count);

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .ok();
}
