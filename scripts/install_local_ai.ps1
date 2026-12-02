param([string]$Proxy)

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'TiyuZhijiao\ai'
New-Item -ItemType Directory -Path $root -Force | Out-Null

function Get-VerifiedDownload([string]$Url, [string]$Path, [string]$Hash, [string]$DownloadProxy) {
    $partial = "$Path.part"
    if (Test-Path -LiteralPath $Path) {
        if ((Get-FileHash -LiteralPath $Path).Hash -eq $Hash) { return }
        throw "Checksum mismatch in existing file: $Path"
    }
    $curlArgs = @('--fail', '--location', '--retry', '2', '--connect-timeout', '15')
    if ($DownloadProxy) { $curlArgs += @('--proxy', $DownloadProxy) }
    & curl.exe @curlArgs --continue-at - --output $partial $Url
    if ($LASTEXITCODE -ne 0) { throw "Download failed: $Url" }
    if ((Get-FileHash -LiteralPath $partial).Hash -ne $Hash) {
        throw "Download checksum mismatch: $partial"
    }
    Move-Item -LiteralPath $partial -Destination $Path
}

$runtime = Join-Path $root 'runtime'
$server = Join-Path $runtime 'llama-server.exe'
if (-not (Test-Path -LiteralPath $server)) {
    $tempZip = Join-Path $env:TEMP 'tiyu-llama-b12815-win-cpu-x64.zip'
    Get-VerifiedDownload 'https://github.com/ggml-org/llama.cpp/releases/download/b12815/llama-b12815-bin-win-cpu-x64.zip?download=1' $tempZip '8167d30d05420295ade9b9db3e73d0325aca75b72ced25c030d5dd3d7b0fde5a' $Proxy
    Expand-Archive -LiteralPath $tempZip -DestinationPath $runtime -Force
    if (-not (Test-Path -LiteralPath $server)) { throw 'llama-server.exe is missing after extraction' }
}

$model = Join-Path $root 'qwen2.5-1.5b.gguf'
Get-VerifiedDownload 'https://modelscope.cn/models/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/master/qwen2.5-1.5b-instruct-q4_k_m.gguf?download=true' $model '6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e' ''
Write-Output "Local model is ready: $root"
