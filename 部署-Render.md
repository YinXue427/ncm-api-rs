# 部署到 Render（Docker，免费档）

容器镜像已就绪，仓库里 `Dockerfile` 是唯一配置，不需要再改代码。

## 步骤

1. 打开 <https://dashboard.render.com> → **Sign in with GitHub**（用 YinXue427 授权）。
2. 右上 **New +** → **Web Service**。
3. 选仓库 **YinXue427/ncm-api-rs** → Connect。
4. 表单按下面填：

   | 字段 | 值 |
   | --- | --- |
   | Name | `ncm-api`（决定域名：ncm-api.onrender.com，重名会自动加后缀） |
   | Region | **Singapore**（离网易云最近，避免风控） |
   | Branch | `main` |
   | Language / Runtime | **Docker**（识别到 Dockerfile 会自动选中） |
   | Instance Type | **Free** |

5. **Environment Variables** 加两条：

   ```
   NCM_TIMEOUT=15
   CORS_ALLOW_ORIGIN=*
   ```

6. **Create Web Service**，等构建（首次 4–8 分钟，日志会刷 cargo 编译）。
7. 顶部出现 `https://xxx.onrender.com` 后，打开 `https://xxx.onrender.com/toplist` 验证。

## 免费档的注意点

- 15 分钟无请求会休眠，下一次请求冷启动约 30–60 秒。不想等就挂一个免费的 UptimeRobot 每分钟 ping `/`。
- 512 MB 内存足够（实测峰值 < 80 MB）。
- 推送 `main` 会自动重新部署。

## 换 VPS / 其他 Docker 平台

镜像通用，任何能跑 Docker 的地方都一样：

```bash
docker build -t ncm-api .
docker run -d --restart=always -p 3000:3000 -e CORS_ALLOW_ORIGIN='*' ncm-api
```

前面挂 Nginx 加 TLS 即可，前端接口地址填 `https://你的域名`。
