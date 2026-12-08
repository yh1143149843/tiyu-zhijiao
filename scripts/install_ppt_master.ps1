$ErrorActionPreference = "Stop"
$modules = Join-Path $env:LOCALAPPDATA "TiyuZhijiao/ppt-master-python"
python.exe -m pip install --disable-pip-version-check --target $modules "python-pptx==1.0.2"
if ($LASTEXITCODE -ne 0) { throw "PPT Master 依赖安装失败" }
