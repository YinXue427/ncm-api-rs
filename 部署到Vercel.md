# 后端部署到 Vercel

工程已按 Vercel 官方 Rust runtime 配好，不用改代码，三条命令就能上线。

## 1. 一次性准备

```bash
npm i -g vercel
vercel login          # 选 GitHub / 邮箱，浏览器点确认
```

## 2. 部署

### 方式 A：命令行（最快）

```bash
cd ncm-api-rs
vercel --prod
```

首次会交互问几句，按这样答：

- `Set up and deploy?` → **Y**
- `Which scope?` → 选你自己的账号
- `Link to existing project?` → **N**
- `What's your project's name?` → 随便，如 `ncm-api`
- `In which directory is your code located?` → **./**（直接回车）

然后它会 `cargo build --release`，**冷编译 5–10 分钟**（Rust + LTO，Vercel 上限 45 分钟，正常等）。结束会打印 `https://ncm-api-xxx.vercel.app`。

后续改代码再发版就直接 `vercel --prod`。

### 方式 B：GitHub 导入（不用装 Node）

1. 把 `ncm-api-rs/` 推到 GitHub（`.gitignore` 已排除 `target/`、`.env`）
2. Vercel 控制台 → Add New → Project → 选这个仓库
3. **Root Directory 选 `ncm-api-rs`**（仓库根就是它的话留空）
4. Framework Preset 保持 `Other`，Build/Output 都不要填，直接 Deploy

Vercel 会自己认出 `Cargo.toml` 和 `src/main.rs`（Lambda 模式下自动走 VercelLayer），之后每次 push 自动发布。

## 3. 配环境变量

Vercel 项目 → **Settings → Environment Variables**：

| 变量 | 值 | 说明 |
| --- | --- | --- |
| `NETEASE_COOKIE` | `MUSIC_U=...; __csrf=...` | 可选。想去掉前端传 cookie 就填这里 |
| `CORS_ALLOW_ORIGIN` | `https://yinxue.wuaze.com` | 留空则允许所有来源 |
| `NCM_TIMEOUT` | `30` | 上游超时秒数 |

加完变量要 **Redeploy** 一次才生效。

## 4. 验一条

```bash
BASE=https://你的域名.vercel.app

curl "$BASE/"                        # 应返回接口文档页 HTML
curl "$BASE/toplist" | head -c 200   # 应返回 code:200 + 榜单
curl "$BASE/song/url/v1?id=33894312&level=exhigh"
```

第三条最关键：如果 `data[0].url` 是 `http://m7.music.126.net/...` 就成功了；如果是 `null` + `code:404`，说明被风控（见下面第 6 条）。

## 5. 前端指过去

拿到 Vercel 域名后，改其中一个地方即可：

- 页面里「我的 → 设置 → 接口地址」填 `https://你的域名.vercel.app`（存 localStorage，优先生效）
- 或改 `frontend/js1/core.js` 第 7 行 `DEFAULT_API_BASE`

Vercel 默认给你 HTTPS，之前 http 后端会被浏览器拦的 mixed content 问题自动消失。

## 6. 必须知道的限制

| 项 | 限制 | 影响 |
| --- | --- | --- |
| 响应体 | 4.5 MB | `/playlist/track/all?limit=1000` 超大歌单会超，前端把 limit 降到 300 内 |
| 执行时长 | Hobby 60s / Pro 300s | 本服务单次 1–3s，够用 |
| 冷启动 | 每次新进程 | xeapi 公钥缓存不跨实例，冷启动首请求多约 1s |
| 出口 IP | AWS 机房 | **最大风险**：网易云对云 IP 风控更严，`/song/url/v1` 可能拿不到链接 |
| 计划 | Hobby 仅限非商业用途 | 自己听歌没问题 |

### 如果音频链接拿不到

不是代码问题，是 IP 被网易云判风险。两条退路：

1. 换区域：`vercel.json` 里 `"regions": ["hkg1"]` 已设香港，可再试 `["sin1"]`（新加坡）
2. 换机器：任意 VPS 上 `docker build -t ncm-api ./ncm-api-rs && docker run -d -p 3000:3000 ncm-api`，配 Nginx + 证书，行为与本地完全一致

## 7. 万一 TLS 报错

本机为了绕过代理证书，用的是系统证书库（`rustls-tls-native-roots`）。Vercel 的 Amazon Linux 一般有这个证书库，但如果日志里出现 `InvalidCertificate(UnknownIssuer)`，把 `Cargo.toml` 里这一行改成内置证书即可：

```toml
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls-webpki-roots", "gzip", "brotli", "deflate", "json"] }
```

改完重新 `vercel --prod`。

## 8. 本地调试函数

```bash
vercel dev            # 用 Vercel 的运行时在本地跑 api/index，端口 3000
```

不想装 CLI 也行，直接 `cargo run --bin ncm-api-rs`，走的是同一套 Router。
