#!/usr/bin/env bash
# Build the Rust helpers as the desktop user, without sudo.
# A pinned, checksum-verified Rust toolchain is added only when Cargo is absent.
WSI_RUSTUP_URL="https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init"
WSI_RUSTUP_SHA256="b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55"
WSI_MUSL_TARGET="x86_64-unknown-linux-musl"

# Find a working Cargo and the variables it needs. run_as_target replaces HOME,
# so a rustup Cargo outside that home must be told where its toolchain is.
# Parameters: none. Returns: zero with WSI_CARGO set, one when none works.
wsi_find_cargo() {
    local candidate root rustup_home
    for candidate in "$(command -v cargo || true)" "$TARGET_HOME/.cargo/bin/cargo"; do
        [[ -x "$candidate" ]] || continue
        root="$(cd "$(dirname "$candidate")/.." && pwd)"
        WSI_CARGO=(env PATH="$root/bin:$PATH")
        rustup_home="${RUSTUP_HOME:-$(dirname "$root")/.rustup}"
        if [[ -d "$rustup_home" ]]; then
            WSI_CARGO+=(RUSTUP_HOME="$rustup_home" CARGO_HOME="${CARGO_HOME:-$root}")
        fi
        if run_as_target "${WSI_CARGO[@]}" "$candidate" --version >/dev/null 2>&1; then
            return 0
        fi
    done
    return 1
}

# Install the pinned minimal Rust toolchain in the desktop user's home.
# Parameters: none. Returns: zero when installed, one on any failure.
wsi_install_rust() {
    if [[ "$(uname -m)" != x86_64 ]]; then
        wsi_log ERROR 'install Rust from https://rustup.rs, then run this again'
        return 1
    fi
    wsi_log INFO "Cargo not found; installing Rust in $TARGET_HOME/.cargo"
    local folder status=0
    folder="$(run_as_target mktemp -d)" || return 1
    run_as_target curl --proto '=https' --tlsv1.2 -fsSL "$WSI_RUSTUP_URL" -o "$folder/rustup-init" &&
        printf '%s  %s\n' "$WSI_RUSTUP_SHA256" "$folder/rustup-init" | run_as_target sha256sum -c --status &&
        run_as_target chmod 755 "$folder/rustup-init" &&
        run_as_target env CARGO_HOME="$TARGET_HOME/.cargo" RUSTUP_HOME="$TARGET_HOME/.rustup" \
            "$folder/rustup-init" -y --default-toolchain stable --profile minimal --no-modify-path >&2 ||
        status=1
    run_as_target rm -rf "$folder"
    (( status == 0 )) || wsi_log ERROR 'the Rust toolchain could not be downloaded and verified'
    return "$status"
}

# Build the release binaries and set WSI_BIN_DIR to their folder. Without a C
# linker, use Rust's bundled one with the self-contained musl target.
# Parameters: none. Returns: zero when built, one on failure.
wsi_build() {
    wsi_find_cargo || { wsi_install_rust && wsi_find_cargo; } || return 1
    local -a options=(--manifest-path "$SCRIPT_DIR/Cargo.toml" --target-dir "$SCRIPT_DIR/target" --locked --release --quiet)
    WSI_BIN_DIR="$SCRIPT_DIR/target/release"
    if ! command -v cc >/dev/null; then
        run_as_target "${WSI_CARGO[@]}" rustup target add "$WSI_MUSL_TARGET" >&2 || return 1
        WSI_CARGO+=(RUSTFLAGS="-Clinker=rust-lld -Clink-self-contained=yes")
        options+=(--target "$WSI_MUSL_TARGET")
        WSI_BIN_DIR="$SCRIPT_DIR/target/$WSI_MUSL_TARGET/release"
    fi
    wsi_log INFO 'building the lwsi command'
    run_as_target "${WSI_CARGO[@]}" cargo build "${options[@]}" >&2 || {
        wsi_log ERROR 'the Rust build failed; nothing was installed'
        return 1
    }
}
