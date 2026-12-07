// Each conversion gets its own worker so selecting a new file can cancel immediately.
self.onmessage = async ({data: file}) => {
  try {
    const ready = new Promise((resolve, reject) => {
      self.Module = {
        locateFile: name => new URL('./engine/' + name, self.location.href).href,
        onRuntimeInitialized: resolve,
        onAbort: reason => reject(new Error(String(reason))),
      };
      importScripts('./engine/pdfium.js');
    });
    importScripts('./engine/pdf2md.js');
    const [rust] = await Promise.all([
      wasm_bindgen({module_or_path: './engine/pdf2md_bg.wasm'}), ready,
    ]);
    // pdfium-render 0.8 calls this initialization alias on Emscripten builds.
    self.Module._PDFium_Init = self.Module._FPDF_InitLibrary;
    if (!wasm_bindgen.initialize_pdfium_render(self.Module, rust, false)) {
      throw new Error('Could not initialize PDFium.');
    }
    const markdown = wasm_bindgen.convert_pdf(new Uint8Array(await file.arrayBuffer()));
    self.postMessage({markdown});
  } catch (error) {
    self.postMessage({error: 'Could not convert this PDF. ' + (error?.message || String(error))});
  }
};
