//! Vercel serverless 入口
//!
//! 所有请求经 `vercel.json` 的 rewrite 打到这个函数，再交给同一个 axum Router。
//! `VercelLayer` 负责把 Vercel 的请求/响应桥接成 axum 能吃的 HTTP 类型。

use ncm_api_rs::config::Config;
use ncm_api_rs::server;
use ncm_api_rs::util::request::AppState;
use tower::ServiceBuilder;
use vercel_runtime::axum::VercelLayer;
use vercel_runtime::Error;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let config = Config::from_env();
    let state = AppState::new(config);
    let router = server::build_router(state);

    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(router);

    vercel_runtime::run(app).await
}
