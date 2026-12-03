param([string]$ImagePath)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]
$null = [Windows.Graphics.Imaging.BitmapDecoder,Windows.Graphics.Imaging,ContentType=WindowsRuntime]
$null = [Windows.Media.Ocr.OcrEngine,Windows.Foundation,ContentType=WindowsRuntime]
$null = [Windows.Globalization.Language,Windows.Globalization,ContentType=WindowsRuntime]
$asTask = [System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
  $_.Name -eq 'AsTask' -and $_.IsGenericMethod -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
} | Select-Object -First 1
function Await($operation, $type) {
  $task = $asTask.MakeGenericMethod($type).Invoke($null, @($operation))
  $task.GetAwaiter().GetResult()
}
$engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromLanguage([Windows.Globalization.Language]::new('zh-Hans'))
if (!$engine) { throw 'Chinese OCR language unavailable. Install the Chinese (Simplified) OCR feature in Windows Language settings.' }
$file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($ImagePath)) ([Windows.Storage.StorageFile])
$stream = Await ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
try {
  $decoder = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
  if ([Math]::Max($decoder.PixelWidth, $decoder.PixelHeight) -gt [Windows.Media.Ocr.OcrEngine]::MaxImageDimension) {
    $scale = [Windows.Media.Ocr.OcrEngine]::MaxImageDimension / [Math]::Max($decoder.PixelWidth, $decoder.PixelHeight)
    $transform = [Windows.Graphics.Imaging.BitmapTransform]::new()
    $transform.ScaledWidth = [Math]::Max(1, [int]($decoder.PixelWidth*$scale))
    $transform.ScaledHeight = [Math]::Max(1, [int]($decoder.PixelHeight*$scale))
    $operation = $decoder.GetSoftwareBitmapAsync([Windows.Graphics.Imaging.BitmapPixelFormat]::Bgra8, [Windows.Graphics.Imaging.BitmapAlphaMode]::Ignore, $transform, [Windows.Graphics.Imaging.ExifOrientationMode]::RespectExifOrientation, [Windows.Graphics.Imaging.ColorManagementMode]::DoNotColorManage)
  } else { $operation = $decoder.GetSoftwareBitmapAsync() }
  $bitmap = Await $operation ([Windows.Graphics.Imaging.SoftwareBitmap])
  try {
    $result = Await ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])
    $words = @(foreach ($line in $result.Lines) {
      foreach ($word in $line.Words) {
        $box = $word.BoundingRect
        [pscustomobject]@{text=$word.Text; x=$box.X+$box.Width/2; y=$box.Y+$box.Height/2; width=$box.Width; height=$box.Height}
      }
    })
    [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
    Add-Type -AssemblyName System.Drawing
    $image = [System.Drawing.Bitmap]::new($ImagePath)
    try {
      function Find-Lines([bool]$vertical) {
        $size = if ($vertical) { $image.Width } else { $image.Height }
        $length = if ($vertical) { $image.Height } else { $image.Width }
        $step = [Math]::Max(1, [int]($length / 120))
        $run = 0
        $last = $null
        for ($pos=0; $pos -le $size; $pos++) {
          $dominant = $null
          if ($pos -lt $size) {
            $colors = @{}
            $samples = 0
            for ($cross=$step; $cross -lt $length-$step; $cross+=$step) {
              $color = if ($vertical) { $image.GetPixel($pos,$cross) } else { $image.GetPixel($cross,$pos) }
              $samples++
              if ($color.GetBrightness() -lt .98) { $colors[$color.ToArgb()]++ }
            }
            $threshold = if ($vertical) { .66 } else { .78 }
            $dominant = $colors.Keys | Where-Object { $colors[$_] -ge $samples*$threshold } | Select-Object -First 1
          }
          if ($null -ne $dominant -and $dominant -eq $last) { $run++; continue }
          if ($run -gt 0 -and $run -le 5) { [Math]::Round(($pos-($run+1)/2)*$bitmap.PixelWidth/$image.Width, 2) }
          $last = $dominant
          $run = if ($null -eq $dominant) { 0 } else { 1 }
        }
      }
      $vertical = @(Find-Lines $true)
      $horizontal = @(Find-Lines $false)
      if ($vertical.Count -ge 6 -and $vertical.Count -le 9 -and $horizontal.Count -ge 3 -and
          $horizontal.Count -le 30 -and $bitmap.PixelWidth -eq $image.Width -and $bitmap.PixelHeight -eq $image.Height) {
        $first = 0
        if ($vertical.Count -ge 7 -and ($vertical[1]-$vertical[0]) -lt .7*($vertical[2]-$vertical[1])) { $first = 1 }
        $refined = @(for ($r=1; $r -lt $horizontal.Count-1; $r++) {
          $top = [int]$horizontal[$r]+2
          $bottom = [int]$horizontal[$r+1]-1
          $labels = ($words | Where-Object { $_.y -gt $horizontal[$r] -and $_.y -lt $horizontal[$r+1] -and $_.x -lt $vertical[$first] } | Sort-Object x).text -join ''
          if ($labels -match '间隔|休息|课间|午餐|眼操') {
            $words | Where-Object { $_.y -gt $horizontal[$r] -and $_.y -lt $horizontal[$r+1] -and $_.x -gt $vertical[$first] }
            continue
          }
          for ($c=$first; $c -lt $vertical.Count-1; $c++) {
            $left = [int]$vertical[$c]+2
            $right = [int]$vertical[$c+1]-1
            if ($right-$left -lt 15 -or $bottom-$top -lt 15) { continue }
            $crop = [Windows.Graphics.Imaging.BitmapTransform]::new()
            $bounds = [Windows.Graphics.Imaging.BitmapBounds]::new()
            $crop.ScaledWidth = $image.Width * 3
            $crop.ScaledHeight = $image.Height * 3
            $bounds.X = $left*3; $bounds.Y = $top*3; $bounds.Width = ($right-$left)*3; $bounds.Height = ($bottom-$top)*3
            $crop.Bounds = $bounds
            $op = $decoder.GetSoftwareBitmapAsync([Windows.Graphics.Imaging.BitmapPixelFormat]::Bgra8, [Windows.Graphics.Imaging.BitmapAlphaMode]::Ignore, $crop, [Windows.Graphics.Imaging.ExifOrientationMode]::IgnoreExifOrientation, [Windows.Graphics.Imaging.ColorManagementMode]::DoNotColorManage)
            $cellBitmap = Await $op ([Windows.Graphics.Imaging.SoftwareBitmap])
            try {
              $cellResult = Await ($engine.RecognizeAsync($cellBitmap)) ([Windows.Media.Ocr.OcrResult])
              foreach ($line in $cellResult.Lines) {
                foreach ($word in $line.Words) {
                  $box = $word.BoundingRect
                  [pscustomobject]@{text=$word.Text; x=$left+($box.X+$box.Width/2)/3; y=$top+($box.Y+$box.Height/2)/3; height=$box.Height/3}
                }
              }
            } finally { $cellBitmap.Dispose() }
          }
        })
        $words = @($words | Where-Object { $_.x -lt $vertical[$first] }) + $refined
      }
      ConvertTo-Json -InputObject @{words=$words; vertical=$vertical; horizontal=$horizontal} -Depth 4 -Compress
    } finally { $image.Dispose() }
  } finally { $bitmap.Dispose() }
} finally { $stream.Dispose() }
