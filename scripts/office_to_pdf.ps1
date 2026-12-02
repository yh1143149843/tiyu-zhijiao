$ErrorActionPreference = 'Stop'
$source = $env:TIYU_CONVERT_SOURCE
$target = $env:TIYU_CONVERT_TARGET
$extension = [IO.Path]::GetExtension($source).ToLowerInvariant()
$app = $null
$doc = $null
$hadOpen = $true
switch -Regex ($extension) {
    '^\.(doc|docx|odt)$' { $kind = 'word'; $ids = 'Word.Application','KWPS.Application'; break }
    '^\.(xls|xlsx|ods)$' { $kind = 'excel'; $ids = 'Excel.Application','KET.Application'; break }
    '^\.(ppt|pptx|odp)$' { $kind = 'ppt'; $ids = 'PowerPoint.Application','KWPP.Application'; break }
    default { throw 'Unsupported Office format' }
}
foreach ($id in $ids) {
    try { $app = New-Object -ComObject $id; break } catch {}
}
if (!$app) { throw 'Microsoft Office or WPS Office is required. LibreOffice is also supported.' }
try {
    # Disable automatic macros. Fail closed if the installed automation engine refuses the setting.
    $app.AutomationSecurity = 3
    if ($kind -eq 'word') {
        $hadOpen = $app.Documents.Count -gt 0
        $app.DisplayAlerts = 0
        $doc = $app.Documents.Open($source, $false, $true, $false)
        try { $doc.ExportAsFixedFormat($target, 17) } catch { $doc.SaveAs2($target, 17) }
    } elseif ($kind -eq 'excel') {
        $hadOpen = $app.Workbooks.Count -gt 0
        $app.DisplayAlerts = $false
        $doc = $app.Workbooks.Open($source, 0, $true)
        $doc.ExportAsFixedFormat(0, $target)
    } else {
        $hadOpen = $app.Presentations.Count -gt 0
        $doc = $app.Presentations.Open($source, -1, 0, 0)
        $doc.SaveAs($target, 32)
    }
} finally {
    if ($doc) {
        try {
            if ($kind -eq 'ppt') { $doc.Close() } else { $doc.Close($false) }
        } catch {}
    }
    if (!$hadOpen) { try { $app.Quit() } catch {} }
}

if (!(Test-Path -LiteralPath $target -PathType Leaf)) { throw "No PDF produced" }
exit 0
