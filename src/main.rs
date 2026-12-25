use js_sys::{Function, Object, Reflect, Uint8Array, WebAssembly};
use leptos::{leptos_dom::logging::console_log, mount::mount_to_body, prelude::window, view};
use wasm_bindgen::{prelude::Closure, JsCast, JsValue, UnwrapThrowExt};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use wasminwasm::{string_wasm::StringWasm, App};

const GO_WASM: &[u8] = include_bytes!("../wasm/go.wasm");
const ZIG_WASM: &[u8] = include_bytes!("../wasm/zig.wasm");
const COBOL_WASM: &[u8] = include_bytes!("../wasm/cobol.wasm");

async fn init_go_wasm_func() -> Result<Function, JsValue> {
    let window = window();
    let create_go: Function = Reflect::get(&window, &"createGo".into())?.dyn_into()?;
    let go = create_go.call0(&JsValue::undefined())?;
    let import_object: Object = Reflect::get(&go, &"importObject".into())?.dyn_into()?;
    let result_obj =
        JsFuture::from(WebAssembly::instantiate_buffer(GO_WASM, &import_object)).await?;
    let wasm_instance = Reflect::get(&result_obj, &"instance".into())?;

    let run: Function = Reflect::get(&go, &"run".into())?.dyn_into()?;
    run.call1(&go, &wasm_instance)?;

    Reflect::get(&window, &"stringLenInfo".into())?.dyn_into()
}

async fn init_zig_wasm() -> Result<StringWasm, JsValue> {
    let import_object_env = Object::new();
    let log: Closure<dyn FnMut(JsValue)> =
        Closure::new(|arg: JsValue| web_sys::console::log_1(&arg));
    Reflect::set(
        &import_object_env,
        &"consoleLog".into(),
        log.as_ref().unchecked_ref(),
    )?;
    let import_object = Object::new();
    Reflect::set(&import_object, &"env".into(), &import_object_env)?;
    let result_obj =
        JsFuture::from(WebAssembly::instantiate_buffer(ZIG_WASM, &import_object)).await?;
    let wasm_instance: WebAssembly::Instance =
        Reflect::get(&result_obj, &"instance".into())?.dyn_into()?;
    let exports = Reflect::get(&wasm_instance, &"exports".into())?;

    let say_hello: Function = Reflect::get(&exports, &"sayHello".into())?.dyn_into()?;
    say_hello.call0(&JsValue::undefined())?;

    string_wasm(&exports, "freeu8", "mallocu8", "reverseString")
}

async fn init_cobol_wasm() -> Result<StringWasm, JsValue> {
    let module: WebAssembly::Module =
        JsFuture::from(WebAssembly::compile(&Uint8Array::from(COBOL_WASM)))
            .await?
            .dyn_into()?;

    // The COBOL runtime imports WASI functions for files and the console. Fail them all with
    // "bad file descriptor", because the program only works in memory.
    const WASI_EBADF: i32 = 8;
    let fail = Closure::<dyn Fn() -> i32>::new(|| WASI_EBADF).into_js_value();
    let wasi = Object::new();
    for import in WebAssembly::Module::imports(&module) {
        Reflect::set(&wasi, &Reflect::get(&import, &"name".into())?, &fail)?;
    }
    let import_object = Object::new();
    Reflect::set(&import_object, &"wasi_snapshot_preview1".into(), &wasi)?;

    let wasm_instance: WebAssembly::Instance =
        JsFuture::from(WebAssembly::instantiate_module(&module, &import_object))
            .await?
            .dyn_into()?;
    let exports = wasm_instance.exports();

    let initialize: Function = Reflect::get(&exports, &"_initialize".into())?.dyn_into()?;
    initialize.call0(&JsValue::undefined())?;

    string_wasm(&exports, "free", "malloc", "countCharacters")
}

fn string_wasm(
    exports: &JsValue,
    free: &str,
    malloc: &str,
    func: &str,
) -> Result<StringWasm, JsValue> {
    let export = |name: &str| Reflect::get(exports, &name.into());
    Ok(StringWasm::new(
        export(free)?.dyn_into()?,
        export(malloc)?.dyn_into()?,
        export(func)?.dyn_into()?,
        export("memory")?.dyn_into()?,
    ))
}

fn main() {
    console_log("HELLO RUST!!!!");

    spawn_local(async {
        let go_wasm_func = init_go_wasm_func().await.unwrap_throw();
        let zig_wasm = init_zig_wasm().await.unwrap_throw();
        let cobol_wasm = init_cobol_wasm().await.unwrap_throw();

        mount_to_body(
            move || view! { <App go_wasm_func=go_wasm_func.clone() zig_wasm=zig_wasm.clone() cobol_wasm=cobol_wasm.clone()/> },
        );
    });
}
