use js_sys::Function;
use leptos::prelude::*;
use wasm_bindgen::JsValue;
pub mod string_wasm;
// pub mod go;
use string_wasm::StringWasm;

#[component]
pub fn App(go_wasm_func: Function, zig_wasm: StringWasm, cobol_wasm: StringWasm) -> impl IntoView {
    let (input, set_input) = signal(
        if rand::random::<f32>() < 0.5 {
            "WASM UP YOUR ASS!!!"
        } else {
            "Yup... it's WASM time!"
        }
        .to_string(),
    );
    view! {
        <div class="m-4">
            <h1 class="font-bold text-4xl">"wasminwasm"</h1>
            <div class="p-4 flex flex-col gap-2">
                <div class="flex flex-col">
                    <label class="mb-1" for="input">
                        "put in something:"
                    </label>
                    <input
                        class="p-1 border-solid border rounded-md border-black dark:border-white dark:bg-slate-800"
                        id="input"
                        type="text"
                        prop:value=input
                        on:input=move |ev| { set_input.set(event_target_value(&ev)) }
                    />
                </div>
                <Go input go_wasm_func/>
                <StringWasmSays name="Zig" input wasm=zig_wasm/>
                <StringWasmSays name="COBOL" input wasm=cobol_wasm/>
            </div>
        </div>
    }
}

#[component]
fn Go(input: ReadSignal<String>, go_wasm_func: Function) -> impl IntoView {
    // JS values are not `Send`, which view closures require, so keep them in local storage.
    let go_wasm_func = StoredValue::new_local(go_wasm_func);
    let go_wasm_says = move || {
        go_wasm_func
            .with_value(|f| f.call1(&JsValue::undefined(), &input.get().into()))
            .unwrap()
            .as_string()
            .unwrap()
    };
    view! {
        <div class="flex gap-1">
            <span class="font-semibold">"Go WASM says:"</span>
            <span>{'"'} {go_wasm_says} {'"'}</span>
        </div>
    }
}

#[component]
fn StringWasmSays(
    name: &'static str,
    input: ReadSignal<String>,
    wasm: StringWasm,
) -> impl IntoView {
    let wasm = StoredValue::new_local(wasm);
    let wasm_says = move || match wasm.with_value(|w| w.call(&input.get())) {
        Ok(res) => res,
        Err(e) => {
            web_sys::console::error_1(&e);
            String::from("ERROR!")
        }
    };
    view! {
        <div class="flex gap-1">
            <span class="font-semibold whitespace-nowrap">{name} " WASM says:"</span>
            <span>{'"'} {wasm_says} {'"'}</span>
        </div>
    }
}
