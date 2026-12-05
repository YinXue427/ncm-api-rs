# 一键部署到 Vercel（Windows PowerShell）
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
    Write-Host "需要先装 Node.js：https://nodejs.org" -ForegroundColor Red
    exit 1
}
npm i -g vercel

vercel login

Write-Host "开始构建部署（Rust 编译约 5 分钟，请勿关闭窗口）..." -ForegroundColor Cyan
vercel --prod --yes

"https://yinxue.wuaze.com" | vercel env add CORS_ALLOW_ORIGIN production

Write-Host "重新部署使环境变量生效..." -ForegroundColor Cyan
vercel --prod --yes

Write-Host ""
Write-Host "完成。把上面输出的 https://xxx.vercel.app 填到前端「我的 -> 设置 -> 接口地址」。" -ForegroundColor Green
