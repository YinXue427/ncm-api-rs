#!/usr/bin/env bash
# 一键部署到 Vercel（macOS / Linux）
set -e
cd "$(dirname "$0")"

command -v npm >/dev/null || { echo "需要先装 Node.js：https://nodejs.org"; exit 1; }
npm i -g vercel

vercel login

echo "开始构建部署（Rust 编译约 5 分钟，请勿关闭窗口）..."
vercel --prod --yes

printf 'https://yinxue.wuaze.com\n' | vercel env add CORS_ALLOW_ORIGIN production || true

echo "重新部署使环境变量生效..."
vercel --prod --yes

echo
echo "完成。把上面输出的 https://xxx.vercel.app 填到前端「我的 → 设置 → 接口地址」。"
