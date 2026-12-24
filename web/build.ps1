# Builds the player for websites and phones: assets/web/player.js and player.wasm.z.
# Only needed after a change of the engine (src/) or of web/main.rs.
# Needs Emscripten 3.1.68 and: rustup target add wasm32-unknown-emscripten
param([string]$Emscripten = "D:\RPG-tools\emscripten", [string]$Target = "D:\RPG-tools\web-target", [int]$Jobs = 1)
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$env:EM_CONFIG = "$Emscripten\config.py"
$env:EMCC_CORES = "4"   # with 1, the command for the C library gets too long for Windows
$env:PATH = "$Emscripten\install\emscripten;$env:PATH"
$env:CARGO_TARGET_DIR = $Target
$names = "main", "pq_alloc", "pq_start", "pq_frame", "pq_width", "pq_height", "pq_sound", "pq_saves", "pq_save_len", "pq_save_text", "pq_errors_len", "pq_state_len"
$flags = @("-sMODULARIZE=1", "-sEXPORT_NAME=PixelQuest", "-sENVIRONMENT=web,node", "-sALLOW_MEMORY_GROWTH=1", "-sINITIAL_MEMORY=33554432", "-sSTACK_SIZE=2097152", "-sEXPORTED_RUNTIME_METHODS=HEAPU8,HEAPF32,UTF8ToString", ("-sEXPORTED_FUNCTIONS=" + (($names | ForEach-Object { "_$_" }) -join ",")))
# The last part keeps your user name out of the finished file.
$env:RUSTFLAGS = (($flags | ForEach-Object { "-Clink-arg=$_" }) + "--remap-path-prefix=$env:USERPROFILE=home") -join " "
cargo build --release --target wasm32-unknown-emscripten -j $Jobs --manifest-path "$here\Cargo.toml"
if ($LASTEXITCODE -ne 0) { exit 1 }
$out = "$Target\wasm32-unknown-emscripten\release"
$to = Join-Path $here "..\assets\web"
Copy-Item "$out\player.js" "$to\player.js" -Force
$raw = [IO.File]::ReadAllBytes("$out\player.wasm")
$file = [IO.File]::Create("$to\player.wasm.z")
$z = New-Object IO.Compression.DeflateStream($file, [IO.Compression.CompressionLevel]::Optimal)
$z.Write($raw, 0, $raw.Length); $z.Close(); $file.Close()
"engine: $([int]($raw.Length/1KB)) KB, packed $([int]((Get-Item "$to\player.wasm.z").Length/1KB)) KB"
