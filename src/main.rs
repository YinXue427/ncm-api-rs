//! ncm-api-rs —— 常驻 HTTP 服务入口
//!
//! 本机 / Docker 跑用这个；部署到 Vercel 时用的是 `api/index.rs`。

use ncm_api_rs::config::Config;
use ncm_api_rs::modules;
use ncm_api_rs::server;
use ncm_api_rs::util::request::AppState;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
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