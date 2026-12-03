#!/usr/bin/env bash
# Build and check local Python archives, or test the Python/Rust boundary with the contract fixture.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
package="$root/bindings/python"
mode="${1:-}"
if [[ $# -gt 1 || ( -n "$mode" && "$mode" != "--release" && "$mode" != "--contract-stub" ) ]]; then
  echo "Usage: $0 [--release | --contract-stub] (local archives only)" >&2
  exit 2
fi
mkdir -p "$root/tmp"
output="$(mktemp -d "$root/tmp/charts-wheel.XXXXXXXX")"

if [[ "$mode" == "--contract-stub" ]]; then
  staged="$output/bindings/python"
  mkdir -p "$staged" "$output/crates/richview-charts"
  cp -R "$package"/{Cargo.toml,LICENSE,README.md,native,pyproject.toml,src} "$staged/"
  cp -R "$package/tests/fixtures/rust-facade/." "$output/crates/richview-charts/"
  # Keep the mock wheel distinct from a wheel built with the real renderer.
  for manifest in "$staged/pyproject.toml" "$staged/Cargo.toml"; do
    sed -E 's/^version = "([^"]+)"$/version = "\1+contractstub"/' "$manifest" > "$manifest.stub"
    mv "$manifest.stub" "$manifest"
  done
  package="$staged"
  cargo generate-lockfile --manifest-path "$package/Cargo.toml"
else
  if [[ "$mode" == "--release" ]]; then
    bash "$root/scripts/stage-charts.sh"
    assets_source="$root/dist/charts"
  else
    assets_source="${RICHVIEW_CHARTS_ASSET_DIR:-$root/dist/charts}"
  fi
  assets="$package/src/richview_charts/assets"
  mkdir -p "$assets"
  cp "$assets_source"/richview_charts{.js,_bg.wasm} "$assets/"
  cp -R "$assets_source/fonts" "$assets/"
fi

if [[ "$mode" == "--release" ]]; then
  uv build "$package" --python 3.11 --sdist --out-dir "$output/dist"
  sdists=("$output"/dist/*.tar.gz)
  if [[ ${#sdists[@]} -ne 1 || ! -f "${sdists[0]}" ]]; then
    echo "Expected one source distribution in $output/dist" >&2
    exit 1
  fi
  # Build from the same archive a user would download.
  mkdir "$output/source"
  tar -xzf "${sdists[0]}" -C "$output/source" --strip-components=1
  (
    cd "$output/source"
    for arch in x86_64 aarch64; do
      # Use the cargo-zigbuild version that handles Rust's AArch64 linker flags.
      uv run --no-project --python 3.11 --with maturin==1.16.0 --with ziglang==0.15.2 \
        maturin build --locked --release --zig --compatibility manylinux_2_17 --auditwheel check \
        --target "$arch-unknown-linux-gnu" --out "$output/dist"
      target_wheels=("$output"/dist/*-cp311-abi3-*manylinux_2_17_"$arch"*.whl)
      if [[ ${#target_wheels[@]} -ne 1 || ! -f "${target_wheels[0]}" ]]; then
        echo "Expected one manylinux_2_17 CPython 3.11 abi3 wheel for $arch" >&2
        exit 1
      fi
      uv run --no-project --python 3.11 --with auditwheel==6.6.0 auditwheel show "${target_wheels[0]}"
    done
  )
  wheels=("$output"/dist/*-cp311-abi3-*manylinux_2_17_x86_64*.whl)
else
  uv build "$package" --python 3.11 --wheel --out-dir "$output/dist"
  wheels=("$output"/dist/*-cp311-abi3-*.whl)
fi
if [[ ${#wheels[@]} -ne 1 || ! -f "${wheels[0]}" ]]; then
  echo "Expected one CPython 3.11 abi3 wheel in $output/dist" >&2
  exit 1
fi
UV_NO_PROJECT=1 uv run --with twine==6.2.0 twine check "$output"/dist/*
for archive in "$output"/dist/*; do
  printf 'Archive contents for %s\n' "$archive"
  case "$archive" in
    *.tar.gz) tar -tzf "$archive" ;;
    *.whl)
      unzip -Z1 "$archive"
      unzip -p "$archive" '*dist-info/licenses/*LICENSE' | cmp - "$root/bindings/python/LICENSE"
      ;;
  esac
done

smoke=(python "$root/bindings/python/tests/fixtures/check_wheel.py" "$root/fixtures/charts")
if [[ "$mode" == "--contract-stub" ]]; then
  smoke=(python "$root/bindings/python/tests/fixtures/check_wheel.py" --contract-stub)
fi
for version in 3.11 3.13; do
  venv="$output/venv-$version"
  uv venv --python "$version" "$venv"
  uv pip install --python "$venv/bin/python" "${wheels[0]}"
  VIRTUAL_ENV="$venv" uv run --no-project --active "${smoke[@]}"
  printf 'Installed wheel verified on CPython %s\n' "$version"
done
printf 'Wheel: %s\n' "$output/dist"
