$ErrorActionPreference = 'Stop'
$setup = Join-Path $env:LOCALAPPDATA 'TiyuZhijiao/image-setup'
New-Item -ItemType Directory -Force $setup | Out-Null
function Get-VerifiedDownload($url, $file, $hash, $headers = @()) {
    if ((Test-Path -LiteralPath $file) -and (Get-FileHash -LiteralPath $file).Hash -eq $hash) { return }
    $part = "$file.part"
    if (!(Test-Path -LiteralPath $part) -or (Get-FileHash -LiteralPath $part).Hash -ne $hash) {
        & curl.exe --fail --location --continue-at - --retry 3 --connect-timeout 25 @headers $url --output $part
        if ($LASTEXITCODE -ne 0) { throw "下载中断，可重新运行继续下载：$file" }
    }
    if ((Get-FileHash -LiteralPath $part).Hash -ne $hash) { throw "SHA256 校验失败：$part" }
    Move-Item -LiteralPath $part -Destination $file -Force
}
$portable = Join-Path $setup 'ComfyUI_windows_portable'
if (!(Test-Path -LiteralPath (Join-Path $portable 'python_embeded/python.exe'))) {
    $archive = Join-Path $setup 'comfyui.7z'
    Get-VerifiedDownload 'https://api.github.com/repos/Comfy-Org/ComfyUI/releases/assets/815633709?download=1' $archive `
        '62c91355ce9e69615ed3d9eac1fa84e59c1935d5a678610dd7f628121c4b82d9' @('-H','Accept: application/octet-stream')
    & tar.exe -xf $archive -C $setup
    if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath (Join-Path $portable 'ComfyUI/main.py'))) {
        throw "无法解压 ComfyUI 便携版。"
    }
}
$model = Join-Path $setup 'model.safetensors'
Get-VerifiedDownload 'https://huggingface.co/Comfy-Org/stable-diffusion-1.5/resolve/main/v1-5-pruned-emaonly-fp16.safetensors?download=true' `
    $model 'e9476a13728cd75d8279f6ec8bad753a66a1957ca375a1464dc63b37db6e3916'
$checkpoint = Join-Path $portable 'ComfyUI/models/checkpoints/v1-5-pruned-emaonly-fp16.safetensors'
if (!(Test-Path -LiteralPath $checkpoint)) { Copy-Item -LiteralPath $model -Destination $checkpoint }
Write-Output $portable
