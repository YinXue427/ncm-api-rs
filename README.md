# ncm-api-rs

把 [NeteaseCloudMusicApiEnhanced](https://github.com/neteasecloudmusicapienhanced/api-enhanced)（Node.js 版网易云音乐 API，459 个接口模块）用 Rust 重写的服务端：axum 0.8 + tokio + reqwest 0.12。

**当前状态：框架 100% 移植，业务接口移植 85 个**（覆盖搜索、歌曲、歌单、专辑、歌手、MV、电台、榜单、评论、用户、登录、推荐、听歌记录、相似推荐 14 个模块）。其余接口可按本文「移植新接口」三步范式机械照搬。

- 加密协议与上游逐字节对齐：weapi / eapi / linuxapi / xeapi（含 X25519 公钥 bootstrap）
- 与上游 Node 服务做过 41 个接口的逐字段对比：13 个字节级一致，其余差异仅为 CDN 镜像域名（p3 / p4）、Node 大整数精度丢失、动态字段（播放量、URL 签名）
- 12 个单元测试，全部与 Node 输出一致

## 快速开始

```bash
cargo run --bin ncm-api-rs    # 常驻服务，监听 0.0.0.0:3000
PORT=3000 cargo run --bin ncm-api-rs
cargo test                    # 12 个加密向量回归测试
```

打开 `http://127.0.0.1:3000/` 是自动生成的接口文档页（按模块分组，可直接点开调试）。

```bash
curl "http://127.0.0.1:3000/search?keywords=周杰伦&limit=5"
curl "http://127.0.0.1:3000/song/url/v1?id=186016&level=exhigh"
curl "http://127.0.0.1:3000/lyric?id=186016"
```

Docker：

```bash
docker build -t ncm-api-rs .
docker run -p 3000:3000 ncm-api-rs
```

配置项见 `.env.example`（与上游 `.env` 同名同义，`PORT` / `HOST` / `NETEASE_COOKIE` / `CORS_ALLOW_ORIGIN` / `NCM_*_DOMAIN` / `NCM_ENCRYPT_RESPONSE` / `NCM_TIMEOUT`）。

## 部署到 Vercel

工程已经带好 Vercel 的 Rust runtime 配置（`src/main.rs`（Lambda 模式下自动走 VercelLayer） + `vercel.json` + `[[bin]]`），根目录直接 `vercel deploy` 即可，不需要改代码。

```bash
npm i -g vercel      # 只需一次
vercel login
cd ncm-api-rs
vercel               # 首次会问项目名/目录，然后构建
vercel --prod        # 发到生产域名
```

**原理**：Vercel 的 Rust runtime 把 `Cargo.toml` 里的 `[[bin]]` 编译成一个函数，路由名取源文件路径（即 `/src/main`）。`src/main.rs`（Lambda 模式下自动走 VercelLayer） 用 `vercel_runtime::axum::VercelLayer` 把函数桥接成 axum 的 Router，`vercel.json` 再把 `/(.*)` 全部 rewrite 到 `/src/main`，所以路径、query、Cookie 原样透传，等于把整个服务塞进了一个函数。

必须配的环境变量（Vercel 项目 → Settings → Environment Variables）：

| 变量 | 说明 |
| --- | --- |
| `NETEASE_COOKIE` | 想固定一个账号就填；不填则靠前端 `?cookie=` 透传 |
| `CORS_ALLOW_ORIGIN` | 例如 `https://yinxue.wuaze.com`，留空表示允许所有来源 |
| `NCM_TIMEOUT` | 上游请求超时秒数，默认 30 |

**Vercel 上的硬限制**（踩过一次就知道）：

- 函数响应体上限 **4.5 MB**。`/playlist/track/all?limit=1000` 遇到超大歌单可能超，建议前端把 limit 降到 300
- 单次执行时长：Hobby 60s / Pro 300s，本服务单次都在 1-3s，够用
- 每次调用是全新进程，xeapi 公钥缓存不跨实例，冷启动首次请求会多花约 1s
- **最大的实际风险是 IP**：Vercel 出口是 AWS 机房 IP，网易云对云 IP 的风控更严。本地跑 `/song/url/v1` 稳定返回链接，部署到 Vercel 后有概率拿到 `code:404` 或空 url。先用 Preview 域名测一条 `?id=33894312&level=exhigh` 确认，再决定是否换 VPS（Dockerfile 已备好）

如果被云 IP 拦，退路是任意一台小机器跑 `docker build` + `docker run -p 3000:3000`，行为与本地完全一致。

## 与上游的结构对应

刻意贴着 Node 版的分层，方便对着源码移植：

| 上游 | 本工程 | 说明 |
| --- | --- | --- |
| `server.js` 动态加载 `module/*.js` | `src/modules/*.rs` 各自导出 `routes()`，`server.rs` 汇总 | 文件名 `_` 转 `/` 即路由 |
| `(query, request) => ({status, body, cookie})` | `fn(Ctx, Params) -> Fut`，返回 `ApiResponse` | 签名一一对应 |
| `util/option.js` `createOption` | `Params::option(Crypto)` | query + cookie → 请求参数 |
| `util/request.js` `createRequest` | `AppState::request(uri, data, Options)` | 选加密、拼 header/cookie、发请求、解响应、归一化状态码 |
| `util/crypto.js` | `src/util/crypto.rs` + `src/util/xeapi.rs` | weapi / eapi / linuxapi / xeapi（neapi 回落 eapi） |
| `util/index.js` cookieToJson | `src/util/cookie.rs` | Cookie 读写、默认值注入 |
| 响应 `code` 归一化（201/302/400/502/800-803 → 200） | `normalize_code` | 同上游 |

`Crypto` 枚举：`Api` / `Eapi` / `Weapi` / `LinuxApi` / `Xeapi`。`Api` 就是明文直连，`neapi` 因依赖另一套 zstd + chacha20 配置下发，暂回落 `eapi`（代码里有注释）。

### 加密细节

- weapi：AES-128-CBC 两层 + 自定义 RSA（`010001` / 固定模数），`encSecKey` 256 hex
- eapi：AES-128-ECB，`-36cd479b6b5-` 拼接 url 与 JSON，响应需解密
- linuxapi：AES-128-ECB（`linuxapiKey`）
- xeapi：`R` = AES-256-ECB(staticKey, `version|`)；`C` = AES-256-ECB(staticKey) → 逐字节变换 → AES-128-ECB(dynamicKey)；`S` = X25519 协商 + HKDF-HMAC-SHA256 派生 + AES-128-GCM，公钥通过 `/api/bsr/sk/get` 主动申请并缓存

AES 的 PKCS7 + CBC/ECB 是自己用 `aes` crate 实现的（`cbc_encrypt` / `ecb_encrypt`），没有引入 `cbc` crate。

### 两个环境坑（已修）

1. 容器 DNS 只回 IPv6 导致请求失败 → 自实现 `reqwest::dns::Resolve`，IPv4 优先、IPv6 兜底
2. rustls 不信任环境 MITM 证书 → reqwest 改用 `rustls-tls-native-roots`

## 已移植接口（85）

- **搜索**：`/search` `/cloudsearch` `/search/hot` `/search/hot/detail` `/search/suggest` `/search/multimatch`
- **歌曲**：`/song/detail` `/song/url` `/song/url/v1` `/lyric` `/lyric/new` `/check/music` `/like` `/song/like` `/likelist` `/scrobble`
- **歌单**：`/playlist/detail` `/playlist/track/all` `/playlist/create` `/playlist/track/add` `/playlist/tracks` `/playlist/subscribe` `/top/playlist`
- **专辑**：`/album` `/album/newest` `/album/sub`
- **歌手**：`/artists` `/artist/detail` `/artist/songs` `/artist/album` `/artist/top/song` `/artist/list` `/artist/fans` `/artist/sub` `/artist/sublist` `/artist/mv` `/top/artists`
- **MV**：`/mv/detail` `/mv/url` `/mv/first`
- **电台**：`/dj/detail` `/dj/program` `/dj/hot`
- **榜单**：`/toplist` `/toplist/artist` `/top/list`
- **评论**：`/comment/music` `/comment/album` `/comment/playlist` `/comment/mv` `/comment/dj`
- **用户**：`/user/detail` `/user/account` `/user/playlist` `/user/subcount` `/user/level` `/user/cloud` `/user/follows` `/user/followeds` `/follow`
- **登录**：`/login/status` `/login/refresh` `/logout` `/login/qr/key` `/login/qr/create` `/login/qr/check` `/login/cellphone` `/captcha/sent` `/captcha/verify` `/register/anonimous`
- **推荐**：`/personalized` `/personalized/newsong` `/personal/fm` `/recommend/resource` `/recommend/songs`
- **听歌记录**：`/record/recent/song` `/record/recent/playlist` `/record/recent/album` `/record/recent/dj` `/record/recent/video`
- **相似推荐**：`/simi/song` `/simi/playlist` `/simi/artist`

## 移植新接口（三步）

以 `/song/url` 的 v0 版本为例，一个接口就是一个函数 + 一行注册：

**1. 读上游 `module/<file>.js`，把 `data` 和 `createOption` 的类型照抄下来**

```js
// module/song_url.js
const data = { ids: '[' + query.id + ']', br: parseInt(query.br || 999000) }
return request(`/api/song/enhance/player/url`, data, createOption(query, 'eapi'))
```

**2. 在对应 `src/modules/*.rs` 里写同构函数**

```rust
use super::{Ctx, Fut, Route};
use crate::util::request::Crypto;
use crate::util::Params;
use serde_json::json;

pub fn song_url(st: Ctx, p: Params) -> Fut {
    Box::pin(async move {
        let data = json!({
            "ids": format!("[{}]", p.req("id")?),
            "br": p.i64_or("br", 999000),
        });
        st.request("/api/song/enhance/player/url", data, p.option(Crypto::Eapi))
            .await
    })
}

pub fn routes() -> Vec<Route> {
    vec![
        // ... 已有的
        Route::new("/song/url", "歌曲播放链接（v0，按 br）", song_url),
    ]
}
```

**3. `cargo run` 即可访问**，`/` 文档页会自动出现新条目。

参数取值助手：`p.req("id")?` 必填、`p.string_or("level", "standard")` 带默认值的字符串、`p.i64_or("limit", 30)` 整数、`p.bool_or("timerstamp", false)` 布尔、`p.has("idx")` 是否存在、`p.option(Crypto::Xxx)` 生成请求参数。全部返回 `ApiError`，直接 `?` 冒泡即可。

需要改 Cookie（比如强制 `os=android`）时：`let mut opt = p.option(Crypto::Eapi); opt.cookie = Some(cookie);`。

## 前端对接实测（YinXue Milayer）

已用真实浏览器（Chromium + 前端源码）跑通整条链路，前端只需把接口地址指向本服务：

- 首页：`/toplist` `/personalized` `/user/account` `/user/playlist` `/likelist` `/song/detail` `/artist/sublist` 全部 200
- 搜索：`/cloudsearch`（type=1/10/100/1000/1004 五类并发）+ `/search/suggest`
- 播放：`/song/url/v1?level=exhigh` 返回可直连 CDN，`audio` 直接可以播；`/lyric/new` 提供逐字歌词
- 我的：`/user/playlist` `/likelist` `/artist/sublist` `/recommend/songs` `/playlist/detail`
- 歌手页：`/artist/detail` `/artists` `/artist/album` `/artist/mv`

登录态靠 `?cookie=` 透传（前端把 `MUSIC_U` 存 localStorage 后每次请求带上），服务端不需要保存会话；也可以用 `NETEASE_COOKIE` 环境变量在服务端固定一个账号。

## 未移植 / 已知差异

- `neapi` 加密（zstd + chacha20 配置下发）：暂回落 `eapi`
- `clientSign` / `checkToken` v2、v3 风控链路
- `unblock` 解灰：依赖 `@neteasecloudmusicapienhanced/unblockmusic-utils`（多音源匹配），未移植；`/song/url/v1?unblock=true` 会走原始接口
- `/playlist/subscribe`：上游强制 `checkToken` v2（易盾 Watchman SDK 反作弊 token）；本工程只带静态 `checkToken`，服务端会返回 405「操作过于频繁」，实测上游 Node 同样返回 405，属服务端风控而非移植缺陷
- `/cloud` 上传：需要 multipart 文件流
- xeapi 会话复用（`x-encr-ssid` / `sskey`）：目前每次请求独立协商，公钥做了进程内缓存
- 字段差异：Rust 侧不做 `p3`/`p4` CDN 域名重写（上游有时会改写镜像域名）；大整数保持精度（Node 的 `JSON.parse` 会丢 picId 末几位）；整数值浮点按 Node 习惯归一为整数

## 免责声明

仅供学习与自用，接口能力来自网易云音乐官方客户端协议，请遵守网易云音乐用户协议，不要用于商业用途或大规模抓取。上游项目为 MIT License（Copyright (c) 2013-2022 Binaryify），本重写同样遵循 MIT。