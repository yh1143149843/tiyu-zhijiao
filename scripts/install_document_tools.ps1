$ErrorActionPreference = 'Stop'
$dest = Join-Path $env:LOCALAPPDATA 'TiyuZhijiao/conversion-python'
python -m pip install --disable-pip-version-check --target $dest pypdfium2 pdfplumber python-docx openpyxl python-pptx
if ($LASTEXITCODE) { throw 'Document tools installation failed' }
