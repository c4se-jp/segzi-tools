use segzify::Converter;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WebConverter {
    converter: Converter,
}

#[wasm_bindgen]
impl WebConverter {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<WebConverter, JsValue> {
        let converter = Converter::embedded().map_err(|error| JsValue::from_str(&error))?;
        Ok(Self { converter })
    }

    pub fn convert(&self, source: &str) -> Result<String, JsValue> {
        let (output, report) = self.converter.convert(source);
        serde_json::to_string(&serde_json::json!({ "output": output, "report": report }))
            .map_err(|error| JsValue::from_str(&error.to_string()))
    }
}
