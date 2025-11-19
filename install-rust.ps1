# Download and install Rust with MSVC support
$RustDownloadUrl = "https://win.rustup.rs/x86_64"
$OutputPath = "$env:TEMP\rustup-init.exe"

Write-Host "Downloading Rust installer..."
Invoke-WebRequest -Uri $RustDownloadUrl -OutFile $OutputPath

Write-Host "Running Rust installer..."
& $OutputPath -y --default-toolchain stable --profile default

Write-Host "Rust installation complete!"
rustc --version
cargo --version
