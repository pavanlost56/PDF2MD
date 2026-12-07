# PDF2MD

[Open PDF2MD in your browser](https://pavanlost56.github.io/PDF2MD/)

Choose or drop a PDF, convert it, then edit, copy, or download the Markdown. The web version runs PDFium and the desktop app’s Rust conversion code in a browser worker. Files stay on your device. Both versions read embedded PDF text and URI links. Image-only scans need OCR before conversion.

## Run the website locally

Install Rust, then run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
scripts/build-web.sh
python3 -m http.server 8000 --directory target/site
```

Open [the local converter](http://localhost:8000). Rebuild after changing the web assets or Rust code. The build downloads a checksum-pinned PDFium release and includes its licenses in the site. GitHub Actions builds the website on pushes to `main` and uploads the result as the `github-pages` artifact. GitHub Pages serves the root of the `gh-pages` branch. To publish an update, copy the contents of `target/site/` (including `.nojekyll`) into a checkout of `gh-pages`, commit, and push that branch.

## Run the desktop app

On Apple Silicon macOS, open the bundled `PDF to Markdown.app` or run `cargo run --locked` from the repository root. The bundled PDFium dynamic library is for macOS. Run `cargo test --locked --test parity` with a matching native PDFium library in the project root to check the linked, two-page sample.
