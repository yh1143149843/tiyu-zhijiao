param(
  [Parameter(Mandatory=$true)][string]$Jdk,
  [Parameter(Mandatory=$true)][string]$BuildTools,
  [Parameter(Mandatory=$true)][string]$PlatformJar,
  [Parameter(Mandatory=$true)][string]$Keystore,
  [Parameter(Mandatory=$true)][string]$Output
)
$ErrorActionPreference = 'Stop'
if (!$env:TIYU_ANDROID_SIGN_PASSWORD) { throw 'Set TIYU_ANDROID_SIGN_PASSWORD in this process' }
$repo = Split-Path $PSScriptRoot
$out = [IO.Path]::GetFullPath($Output)
$work = Join-Path $env:TEMP ('tiyu-apk-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $work,"$work/classes","$work/dex","$work/assets","$work/res/drawable" | Out-Null
function Run([string]$program,[string[]]$params) {
  & $program @params
  if ($LASTEXITCODE -ne 0) { throw "$program failed with exit $LASTEXITCODE" }
}
try {
  foreach($name in 'index.html','app.js','cloud.js','materials.js','standards-data.js','style.css','app.webmanifest','icon-192.png','icon-512.png') {
    Copy-Item -LiteralPath (Join-Path "$repo/docs" $name) -Destination "$work/assets"
  }
  Copy-Item -LiteralPath "$repo/docs/icon-192.png" -Destination "$work/res/drawable/app_icon.png"
  Run "$BuildTools/aapt2.exe" @('compile','--dir',"$work/res",'-o',"$work/res.zip")
  Run "$BuildTools/aapt2.exe" @('link','-I',$PlatformJar,'--manifest',"$PSScriptRoot/AndroidManifest.xml",'-A',"$work/assets",'-o',"$work/base.apk","$work/res.zip")
  Run "$Jdk/bin/javac.exe" @('-encoding','UTF-8','-source','8','-target','8','-classpath',$PlatformJar,'-d',"$work/classes","$PSScriptRoot/MainActivity.java")
  $env:JAVA_HOME=$Jdk
  $env:Path="$Jdk/bin;$env:Path"
  $classFiles=@(Get-ChildItem -LiteralPath "$work/classes" -Recurse -Filter '*.class' | ForEach-Object FullName)
  Run "$BuildTools/d8.bat" (@('--lib',$PlatformJar,'--min-api','26','--output',"$work/dex")+$classFiles)
  Run "$Jdk/bin/jar.exe" @('uf',"$work/base.apk",'-C',"$work/dex",'classes.dex')
  Run "$BuildTools/zipalign.exe" @('-f','4',"$work/base.apk","$work/aligned.apk")
  Run "$BuildTools/apksigner.bat" @('sign','--ks',$Keystore,'--ks-key-alias','tiyu-zhijiao','--ks-pass','env:TIYU_ANDROID_SIGN_PASSWORD','--out',$out,"$work/aligned.apk")
  Run "$BuildTools/apksigner.bat" @('verify','--verbose',$out)
  Run "$BuildTools/aapt2.exe" @('dump','badging',$out)
} finally {
  if ((Split-Path ([IO.Path]::GetFullPath($work))) -eq [IO.Path]::GetFullPath($env:TEMP).TrimEnd('\')) {
    Remove-Item -LiteralPath $work -Recurse -Force
  }
}
