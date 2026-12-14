use std::net::TcpListener;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::Duration;

use mircc::Compiler;
use mirui::app::App;
use mirui::ecs::MonoClock;
use mirui_live::device::{LiveHost, LiveLimits};
use mirui_live::host::{HostClient, HostEvent, OwnedWireVal, TcpByteStream, TransportRegistry};
use mirui_live::wire::{Caps, CobsLink, WireVal};
use mirvm::{ModelSlotId, ModulePackage, Val, VmRuntime};

const SOURCE_V1: &str = r#"
use mirui::prelude::*;
use mirui::ui::widgets::{Button, Text};

#[model(export)]
pub struct Counter {
    #[observe]
    pub value: i32,
}

#[model]
impl Counter {
    pub fn new() -> Self {
        Self { value: 42 }
    }

    pub fn inc(&mut self) {
        self.value = self.value + 10;
    }
}

#[compose(export)]
pub fn counter_card(counter: model!(Counter)) -> Entity {
    ui! {
        Column(width: Dimension::FULL, height: Dimension::FULL, padding: 8, gap: 4) {
            Text(id: "title", "LIVE v1")
            Text(id: "val", "${ counter.value() }")
            Button(id: "inc", height: 24, "+10") on Tap {
                counter.inc();
            }
        }
    }
}

#[preview(name = "Main", size = (160, 120), theme = "dark")]
pub fn preview_main(counter: model!(Counter)) -> Entity {
    ui! { counter_card(counter) }
}
"#;

const SOURCE_V2: &str = r#"
use mirui::prelude::*;
use mirui::ui::widgets::{Button, Text};

#[model(export)]
pub struct Counter {
    #[observe]
    pub value: i32,
}

#[model]
impl Counter {
    pub fn new() -> Self {
        Self { value: 42 }
    }

    pub fn inc(&mut self) {
        self.value = self.value + 10;
    }
}

#[compose(export)]
pub fn counter_card(counter: model!(Counter)) -> Entity {
    ui! {
        Column(width: Dimension::FULL, height: Dimension::FULL, padding: 8, gap: 4) {
            Text(id: "title", "LIVE v2")
            Text(id: "val", "${ counter.value() }")
            Button(id: "inc", height: 24, "+10") on Tap {
                counter.inc();
            }
        }
    }
}

#[preview(name = "Main", size = (160, 120), theme = "dark")]
pub fn preview_main(counter: model!(Counter)) -> Entity {
    ui! { counter_card(counter) }
}
"#;

fn compile_mirx(source: &str) -> Vec<u8> {
    let compiled = Compiler::new()
        .with_module_name("live_demo")
        .compile_str(source)
        .expect("compile live module");
    ModulePackage::new(compiled.mrvm_bytes)
        .encode_mirx()
        .expect("encode mirx")
}

struct SessionSummary {
    device_name: String,
    layout_nodes: usize,
    final_title: Option<String>,
    saw_device_delta: bool,
}

fn run_tcp_live_session() -> SessionSummary {
    let v1_bytes = compile_mirx(SOURCE_V1);
    let v2_bytes = compile_mirx(SOURCE_V2);

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback TCP");
    let addr = listener.local_addr().expect("local addr");
    let stop = Arc::new(AtomicBool::new(false));
    let stop_device = Arc::clone(&stop);
    let trigger_device_edit = Arc::new(AtomicBool::new(false));
    let trigger_device_edit_rx = Arc::clone(&trigger_device_edit);

    let device = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept live host");
        let link = CobsLink::<TcpByteStream, 2048>::new(
            TcpByteStream::from_stream(stream).expect("nonblocking tcp stream"),
        );

        let mut app = App::headless(160, 120);
        app.with_default_widgets().with_default_systems();
        app.add_resource(MonoClock::manual(0));

        let mut limits = LiveLimits::desktop();
        limits.telemetry_interval_ms = 0;
        limits.model_sync_interval_ms = 5;

        let mut live = LiveHost::new(link)
            .with_device_name("Desktop-Live-Loopback")
            .with_limits(limits);
        live.attach(&mut app);

        let mut now_ms: u64 = 0;
        while !stop_device.load(Ordering::Relaxed) {
            let report = live.poll(&mut app, now_ms);
            if report.force_full_render {
                let _ = app.render();
            }
            if trigger_device_edit_rx.swap(false, Ordering::SeqCst) {
                let _ =
                    VmRuntime::set_model_field(&mut app.world, ModelSlotId(0), 0, Val::i32(777));
                app.step();
                let _ = app.render();
            }
            now_ms += 5;
            thread::sleep(Duration::from_millis(2));
        }

        app.find_by_id("title")
            .and_then(|e| app.text_of(e))
            .map(|s| s.into_owned())
    });

    let registry = TransportRegistry::with_defaults();
    let (link, _) = registry
        .open(&format!("tcp://{addr}"))
        .expect("connect tcp live link");
    let mut client = HostClient::new(link);

    let info = client
        .hello(Duration::from_secs(2))
        .expect("hello handshake");
    assert!(info.caps.contains(Caps::MODEL_MIRROR));
    assert!(info.caps.contains(Caps::LAYOUT_MIRROR));

    let st1 = client
        .upload_module("live_demo", &v1_bytes, 0, true, "")
        .expect("upload v1");
    assert!(matches!(st1, HostEvent::ModuleStatus { ok: true, .. }));

    // Mutate Counter.value from host, then hot-reload v2 preserving model state.
    client
        .set_model_field(0, 0, WireVal::I32(500))
        .expect("set model field");
    thread::sleep(Duration::from_millis(25));

    let st2 = client
        .upload_module("live_demo", &v2_bytes, 0, true, "")
        .expect("upload v2");
    assert!(matches!(st2, HostEvent::ModuleStatus { ok: true, .. }));

    // Query live layout tree from device.
    client.query_layout().expect("query layout");
    let mut events = Vec::new();
    let mut layout_nodes = 0;
    for _ in 0..100 {
        events.clear();
        client.drain_events(&mut events).expect("drain layout");
        if let Some(HostEvent::LayoutSnapshot(snap)) = events
            .drain(..)
            .find(|e| matches!(e, HostEvent::LayoutSnapshot(_)))
        {
            layout_nodes = snap.nodes.len();
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }

    // Trigger a device-side mutation and confirm the ModelDelta mirrors back to host.
    trigger_device_edit.store(true, Ordering::SeqCst);
    let mut saw_device_delta = false;
    for _ in 0..100 {
        events.clear();
        client.drain_events(&mut events).expect("drain delta");
        if events.iter().any(|e| {
            matches!(
                e,
                HostEvent::ModelDelta {
                    slot: 0,
                    field_idx: 0,
                    value: OwnedWireVal::I32(777),
                }
            )
        }) {
            saw_device_delta = true;
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }

    stop.store(true, Ordering::Relaxed);
    let final_title = device.join().expect("join device thread");

    SessionSummary {
        device_name: info.device_name,
        layout_nodes,
        final_title,
        saw_device_delta,
    }
}

fn main() {
    let summary = run_tcp_live_session();
    println!(
        "[mirui-live] device={} title={:?} layout_nodes={} mirrored_delta={}",
        summary.device_name, summary.final_title, summary.layout_nodes, summary.saw_device_delta
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcp_live_session_hot_reloads_and_mirrors_layout_and_model() {
        let summary = run_tcp_live_session();
        assert_eq!(summary.device_name, "Desktop-Live-Loopback");
        assert_eq!(summary.final_title.as_deref(), Some("LIVE v2"));
        assert!(summary.layout_nodes >= 3);
        assert!(summary.saw_device_delta);
    }
}
