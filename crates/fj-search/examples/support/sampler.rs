//! Windows 用の簡易サンプリングプロファイラ (bench_search の `sample`)。別スレッドから対象スレッドを
//! 一時停止して RIP を採取し、実行ファイルの COFF シンボル表で関数名に解決する (インライン展開された
//! 関数は呼び出し元に計上される)。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[repr(C, align(16))]
struct Ctx([u8; 1232]);

extern "system" {
    fn GetCurrentThread() -> isize;
    fn GetCurrentProcess() -> isize;
    fn DuplicateHandle(
        sp: isize,
        sh: isize,
        tp: isize,
        th: *mut isize,
        access: u32,
        inherit: i32,
        opts: u32,
    ) -> i32;
    fn SuspendThread(h: isize) -> u32;
    fn ResumeThread(h: isize) -> u32;
    fn GetThreadContext(h: isize, ctx: *mut Ctx) -> i32;
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetModuleHandleExW(flags: u32, addr: *const u16, out: *mut isize) -> i32;
    fn GetModuleFileNameW(h: isize, buf: *mut u16, n: u32) -> u32;
}

/// 実行ファイル外のアドレスのモジュール名 (DLL)。
fn module_of(rip: u64) -> Option<String> {
    let mut h: isize = 0;
    unsafe {
        // FROM_ADDRESS | UNCHANGED_REFCOUNT
        if GetModuleHandleExW(0x4 | 0x2, rip as *const u16, &mut h) == 0 {
            return None;
        }
        let mut buf = [0u16; 260];
        let n = GetModuleFileNameW(h, buf.as_mut_ptr(), 260) as usize;
        Some(
            String::from_utf16_lossy(&buf[..n])
                .rsplit('\\')
                .next()
                .unwrap_or("")
                .to_string(),
        )
    }
}

/// (アドレス昇順の (VA, 名前), 実際の基底 - 優先基底)。
fn symbols() -> (Vec<(u64, String)>, i64) {
    use object::{Object, ObjectSymbol};
    let exe = std::env::current_exe().unwrap();
    let data = std::fs::read(exe).unwrap();
    let file = object::File::parse(&*data).unwrap();
    let mut v: Vec<(u64, String)> = file
        .symbols()
        .filter(|s| s.kind() == object::SymbolKind::Text && s.address() != 0)
        .filter_map(|s| {
            s.name()
                .ok()
                .map(|n| (s.address(), format!("{:#}", rustc_demangle::demangle(n))))
        })
        .collect();
    v.sort();
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as i64;
    (v, base - file.relative_address_base() as i64)
}

/// `f` を実行する間、呼び出しスレッドの RIP を採取して (最内関数, 外側関数) の上位を表示する。
pub fn profile<R>(f: impl FnOnce() -> R) -> R {
    let mut h: isize = 0;
    unsafe {
        let p = GetCurrentProcess();
        assert!(DuplicateHandle(p, GetCurrentThread(), p, &mut h, 0, 0, 2) != 0);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let rips: Arc<Mutex<Vec<(u64, u64)>>> = Arc::default();
    let (s2, r2) = (stop.clone(), rips.clone());
    let th = std::thread::spawn(move || {
        let mut ctx = Box::new(Ctx([0; 1232]));
        while !s2.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_micros(250));
            unsafe {
                if SuspendThread(h) == u32::MAX {
                    continue;
                }
                ctx.0[0x30..0x34].copy_from_slice(&0x0010_0001u32.to_le_bytes()); // CONTEXT_CONTROL
                if GetThreadContext(h, &mut *ctx) != 0 {
                    let rip = u64::from_le_bytes(ctx.0[0xF8..0x100].try_into().unwrap());
                    let rsp = u64::from_le_bytes(ctx.0[0x98..0xA0].try_into().unwrap());
                    // DLL の葉関数 (memcpy 等) なら [rsp] が呼び出し元の戻り番地のことが多い
                    let ret = if rsp != 0 { *(rsp as *const u64) } else { 0 };
                    r2.lock().unwrap().push((rip, ret));
                }
                ResumeThread(h);
            }
        }
    });
    let r = f();
    stop.store(true, Ordering::Relaxed);
    th.join().unwrap();
    let rips = std::mem::take(&mut *rips.lock().unwrap());
    let (syms, delta) = symbols();
    let mut inner: HashMap<String, usize> = HashMap::new();
    let mut outer: HashMap<String, usize> = HashMap::new();
    let exe_base = unsafe { GetModuleHandleW(std::ptr::null()) } as u64;
    let mut mods: HashMap<u64, Option<String>> = HashMap::new();
    let sym_of = |va: u64| -> String {
        match syms.partition_point(|x| x.0 <= va) {
            0 => "?".to_string(),
            i => syms[i - 1].1.clone(),
        }
    };
    let mut callers: HashMap<String, usize> = HashMap::new();
    for &(rip, ret) in &rips {
        let va = (rip as i64 - delta) as u64;
        let m = mods
            .entry(rip >> 12)
            .or_insert_with(|| module_of(rip))
            .clone();
        if let Some(m) =
            m.filter(|_| unsafe { GetModuleHandleW(std::ptr::null()) } as u64 == exe_base)
        {
            if !m.ends_with("bench_search.exe") {
                let c = sym_of((ret as i64 - delta) as u64);
                let c: String = c
                    .split("::")
                    .collect::<Vec<_>>()
                    .iter()
                    .rev()
                    .take(3)
                    .rev()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("::");
                *callers.entry(format!("[{m}] <- {c}")).or_default() += 1;
                *inner.entry(format!("[{m}]")).or_default() += 1;
                *outer.entry(format!("[{m}]")).or_default() += 1;
                continue;
            }
        }
        let name = match syms.partition_point(|x| x.0 <= va) {
            0 => "?".to_string(),
            i => {
                let n = &syms[i - 1].1;
                // シンボルの無い区間 (CRT 関数の直後など) は次のシンボルまでの距離を付けて区別
                if std::env::var("FJ_SAMPLE_ADDR").is_ok() {
                    format!(
                        "{n} +{:#x} (next {:#x})",
                        va - syms[i - 1].0,
                        syms.get(i).map_or(0, |x| x.0 - syms[i - 1].0)
                    )
                } else {
                    n.clone()
                }
            }
        };
        let short: String = name
            .split("::")
            .collect::<Vec<_>>()
            .iter()
            .rev()
            .take(3)
            .rev()
            .cloned()
            .collect::<Vec<_>>()
            .join("::");
        *inner.entry(short).or_default() += 1;
        *outer
            .entry(name.split("::").next().unwrap_or("?").to_string())
            .or_default() += 1;
    }
    let n = rips.len().max(1) as f64;
    for (title, m) in [
        ("関数", inner),
        ("crate", outer),
        ("DLL の呼び出し元 ([rsp] 推定)", callers),
    ] {
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        println!("[sample] {} サンプル, {title}:", rips.len());
        for (name, c) in v.into_iter().take(30) {
            println!("  {:5.1}%  {name}", c as f64 / n * 100.0);
        }
    }
    r
}
