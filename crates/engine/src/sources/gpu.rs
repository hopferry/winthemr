//! Graphics card load, memory and temperature, the way Task Manager reads them.
use super::{worker::Signals, Board};
use std::{collections::HashMap, time::Duration};
use windows::{
    core::{w, PCWSTR},
    Wdk::Graphics::Direct3D::*,
    Win32::System::Performance::*,
};
use winthemr_theme::binding::Value;

pub fn watch(signals: Signals, board: Board) {
    let mut query = Query::open();
    while signals.wait(Some(Duration::from_secs(2))) {
        if let Some(q) = &mut query {
            let (load, memory) = q.read();
            board.set("gpu.percent", Some(Value::Number(load)));
            board.set("gpu.memory", Some(Value::Number(memory)));
        }
        board.set("gpu.temp", temperature().map(Value::Number));
        board.changed();
    }
}

struct Query { query: PDH_HQUERY, load: PDH_HCOUNTER, memory: PDH_HCOUNTER, buffer: Vec<u64> }

impl Query {
    fn open() -> Option<Self> {
        unsafe {
            let mut q = Self { query: Default::default(), load: Default::default(), memory: Default::default(), buffer: vec![] };
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut q.query) != 0 { return None; }
            PdhAddEnglishCounterW(q.query, w!(r"\GPU Engine(*)\Utilization Percentage"), 0, &mut q.load);
            PdhAddEnglishCounterW(q.query, w!(r"\GPU Adapter Memory(*)\Dedicated Usage"), 0, &mut q.memory);
            PdhCollectQueryData(q.query);
            Some(q)
        }
    }

    fn read(&mut self) -> (f64, f64) {
        unsafe { PdhCollectQueryData(self.query); }
        // Every program has an instance per engine. Add programs up per engine;
        // the busiest engine is the load.
        let mut engines: HashMap<String, f64> = HashMap::new();
        for (name, value) in self.values(self.load) {
            let engine = name.find("_luid").map_or(name.as_str(), |at| &name[at..]).to_string();
            *engines.entry(engine).or_default() += value;
        }
        let load = engines.values().copied().fold(0.0, f64::max).min(100.0);
        (load, self.values(self.memory).iter().map(|v| v.1).fold(0.0, f64::max))
    }

    fn values(&mut self, counter: PDH_HCOUNTER) -> Vec<(String, f64)> {
        unsafe {
            let (mut size, mut count) = (self.buffer.len() as u32 * 8, 0);
            for _ in 0..3 {
                let status = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(self.buffer.as_mut_ptr().cast()));
                if status == 0 {
                    let items = std::slice::from_raw_parts(self.buffer.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(), count as usize);
                    return items.iter().filter(|i| i.FmtValue.CStatus == 0).map(|i| (i.szName.to_string().unwrap_or_default(), i.FmtValue.Anonymous.doubleValue)).collect();
                }
                if status != PDH_MORE_DATA { break; }
                self.buffer.resize(size as usize / 8 + 64, 0);
                size = self.buffer.len() as u32 * 8;
            }
        }
        vec![]
    }
}
impl Drop for Query { fn drop(&mut self) { unsafe { PdhCloseQuery(self.query); } } }

/// Degrees Celsius of the hottest card, when its driver tells.
fn temperature() -> Option<f64> {
    unsafe {
        let mut list = [D3DKMT_ADAPTERINFO::default(); 8];
        let mut all = D3DKMT_ENUMADAPTERS2 { NumAdapters: list.len() as u32, pAdapters: list.as_mut_ptr() };
        if D3DKMTEnumAdapters2(&mut all).is_err() { return None; }
        let mut hottest = 0;
        for a in &list[..all.NumAdapters as usize] {
            let mut data = D3DKMT_ADAPTER_PERFDATA::default();
            let mut ask = D3DKMT_QUERYADAPTERINFO { hAdapter: a.hAdapter, Type: KMTQAITYPE_ADAPTERPERFDATA, pPrivateDriverData: (&raw mut data).cast(),
                PrivateDriverDataSize: size_of::<D3DKMT_ADAPTER_PERFDATA>() as u32 };
            if D3DKMTQueryAdapterInfo(&mut ask).is_ok() { hottest = hottest.max(data.Temperature); }
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: a.hAdapter });
        }
        // Tenths of a degree; 0 means unknown.
        (hottest > 0).then_some(f64::from(hottest) / 10.0)
    }
}
