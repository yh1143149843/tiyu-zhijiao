trap { $_ | Out-File -Encoding UTF8 (Join-Path $PSScriptRoot 'install-error.txt'); exit 1 }
$ErrorActionPreference='Stop'
$setup=$PSScriptRoot
function Get-ModelDigest($path) {
    $sha=[Security.Cryptography.SHA256]::Create()
    $stream=[IO.File]::OpenRead($path)
    try { return [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-','') }
    finally { $stream.Dispose(); $sha.Dispose() }
}
function Get-VerifiedDownload($url, $file, $hash, $headers = @()) {
    if ((Test-Path -LiteralPath $file) -and (Get-ModelDigest $file) -eq $hash) { return }
    $part = "$file.part"
    if (!(Test-Path -LiteralPath $part) -or (Get-ModelDigest $part) -ne $hash) {
        & curl.exe --fail --location --continue-at - --retry 3 --connect-timeout 25 @headers $url --output $part
        if ($LASTEXITCODE -ne 0) { throw "Download interrupted: $file" }
    }
    if ((Get-ModelDigest $part) -ne $hash) { Remove-Item -LiteralPath $part; throw "SHA256 mismatch: $part" }
    Move-Item -LiteralPath $part -Destination $file -Force
}
$model = Join-Path $setup 'sd15.safetensors'
Get-VerifiedDownload 'https://huggingface.co/Comfy-Org/stable-diffusion-1.5/resolve/main/v1-5-pruned-emaonly-fp16.safetensors?download=true' `
    $model 'e9476a13728cd75d8279f6ec8bad753a66a1957ca375a1464dc63b37db6e3916'
