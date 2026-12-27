$ErrorActionPreference = "Stop"
$root = Join-Path $env:LOCALAPPDATA 'TiyuZhijiao/schedule-ocr'
$py = Join-Path $root 'Scripts/python.exe'
if (!(Test-Path $py)) {
    python -m venv $root
    if ($LASTEXITCODE) { throw 'Python venv setup failed' }
}
& $py -m pip install rapidocr-onnxruntime==1.4.4 numpy==1.26.4 opencv-python==4.11.0.86 onnxruntime==1.32.0
if ($LASTEXITCODE) { throw 'OCR dependencies failed' }
& $py -I -c "from rapidocr_onnxruntime import RapidOCR; RapidOCR()"
if ($LASTEXITCODE) { throw 'OCR model initialization failed' }
