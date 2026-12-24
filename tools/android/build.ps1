param([string]$D8 = "D:\RPG-tools\android")
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$tmp = Join-Path $env:TEMP "pixelquest-android"
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory "$tmp\stubs", "$tmp\app", "$tmp\out" | Out-Null
$j = "-J-Xmx160m"
& javac $j --release 8 -Xlint:-options -d "$tmp\stubs" (Get-ChildItem "$here\stubs" -Recurse -Filter *.java | ForEach-Object FullName)
& javac $j --release 8 -Xlint:-options -cp "$tmp\stubs" -d "$tmp\app" "$here\MainActivity.java"
& java -Xmx220m -cp "$D8\r8.jar" com.android.tools.r8.D8 --release --min-api 24 --lib "$tmp\stubs" --output "$tmp\out" "$tmp\app\pixelquest\player\MainActivity.class"
Copy-Item "$tmp\out\classes.dex" (Join-Path $here "..\..\assets\android\classes.dex") -Force
"made classes.dex: $((Get-Item "$tmp\out\classes.dex").Length) bytes"
