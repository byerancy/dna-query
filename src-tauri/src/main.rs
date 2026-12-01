#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use dna_core::{
    build_rows, detect_kind, extract_rsids, format_ai_text, format_plain_text, read_preamble,
    scan_path, Hit, Row, KIND_ASA, KIND_IMP, ST_CONFLICT, ST_HIT, ST_MISSING, ST_NOTFOUND,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

// ---------------------------------------------------------------- 数据模型

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct FileMeta {
    path: String,
    name: String,
    kind: String,
    entries: usize,
    header_line: usize,
    preamble_lines: usize,
    /// 导入时的文件大小与修改时间，启动时用来判断文件是否被替换或改动
    #[serde(default)]
    size: u64,
    #[serde(default)]
    mtime: i64,
}

#[derive(Default)]
struct AppState {
    asa: Option<FileMeta>,
    imp: Option<FileMeta>,
    /// 已经扫描过的 rsid → 命中记录（含未命中，值为空数组），避免重复全量扫描
    cache: HashMap<String, Vec<Hit>>,
    /// 历史查询常驻内存，只在启动时读一次盘。
    /// 之前是「读文件 → 改 → 整文件覆盖」，两次查询撞在一起时后写的会读到被截断的空文件，
    /// 一覆盖就把其他历史全抹了。
    history: Vec<HistoryEntry>,
}

impl AppState {
    fn clear(&mut self) {
        self.asa = None;
        self.imp = None;
        self.cache.clear();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryEntry {
    id: String,
    ts: i64,
    text: String,
    total: usize,
    hit: usize,
    /// 当时的完整结果：点历史应当回看那一刻，而不是重跑一遍顶掉时间
    #[serde(default)]
    report: Option<Report>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Config {
    asa: Option<FileMeta>,
    imp: Option<FileMeta>,
}

#[derive(Serialize)]
struct Bootstrap {
    asa: Option<FileMeta>,
    imp: Option<FileMeta>,
    history: Vec<HistoryEntry>,
    /// 文件被改动过、需要重新解析的槽位（asa / imp）
    stale: Vec<String>,
    /// 文件已找不到的提示
    notes: Vec<String>,
}

#[derive(Serialize)]
struct ImportResult {
    asa: Option<FileMeta>,
    imp: Option<FileMeta>,
    notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Report {
    total: usize,
    hit: usize,
    conflict: usize,
    missing: usize,
    notfound: usize,
    rows: Vec<Row>,
    ai_text: String,
    plain_text: String,
    elapsed_ms: u64,
    loaded: Vec<String>,
}

// ---------------------------------------------------------------- 小工具

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

fn config_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("config.json"))
}

fn history_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("history.json"))
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: Option<PathBuf>) -> T {
    let Some(p) = path else { return T::default() };
    let Ok(raw) = std::fs::read_to_string(&p) else { return T::default() };
    match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(err) => {
            // 解析失败不要静默清空：留一份现场，下次启动能查
            let broken = p.with_extension("json.broken");
            let _ = std::fs::rename(&p, &broken);
            eprintln!("配置解析失败（{err}），已备份到 {broken:?}");
            T::default()
        }
    }
}

fn write_json<T: Serialize>(path: Option<PathBuf>, value: &T) {
    if let Some(p) = path {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(value) {
            // 先写临时文件再改名：避免读到写了一半的内容
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, &p);
            }
        }
    }
}

fn persist(app: &tauri::AppHandle, state: &AppState) {
    let cfg = Config {
        asa: state.asa.clone(),
        imp: state.imp.clone(),
    };
    write_json(config_path(app), &cfg);
}

fn load_history(app: &tauri::AppHandle) -> Vec<HistoryEntry> {
    read_json::<Vec<HistoryEntry>>(history_path(app))
}

fn push_history(app: &tauri::AppHandle, st: &mut AppState, entry: HistoryEntry) {
    st.history.retain(|e| e.text != entry.text);
    st.history.insert(0, entry);
    st.history.truncate(30);
    write_json(history_path(app), &st.history);
}

/// 文件指纹：大小 + 修改时间。够用来判断「文件被替换/改动过」，
/// 比每次启动算 SHA256 便宜得多，而且真变了会重新全量扫描，等于二次确认。
fn fingerprint(path: &Path) -> (u64, i64) {
    std::fs::metadata(path)
        .map(|m| {
            let mtime = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            (m.len(), mtime)
        })
        .unwrap_or((0, 0))
}

// ---------------------------------------------------------------- 导入

fn import_one(path: &Path, cache_dir: &Path) -> Result<FileMeta, String> {
    if !path.exists() {
        return Err(format!("文件不存在：{}", path.display()));
    }
    let name = file_name(path);
    let preamble = read_preamble(path, 4096).unwrap_or_default();
    let kind = detect_kind(&preamble, &name);
    let mut sink: Vec<Hit> = Vec::new();
    let stats = scan_path(path, kind, None, &mut sink)
        .map_err(|e| format!("{name}：{e}"))?;

    // 把文件缓存到应用数据目录。
    // 原文件在 ~/Documents 下，受 TCC 保护：每次读都要授权，而且 ad-hoc 签名
    // 的应用一旦重新编译，cdhash 变了系统就把授权作废、重新弹窗。
    // 缓存之后查询只读自己目录，彻底不碰受保护区域。
    let mut stored = path.to_path_buf();
    let dest = cache_dir.join(&name);
    if dest != path && std::fs::create_dir_all(cache_dir).is_ok() {
        if std::fs::copy(path, &dest).is_ok() {
            stored = dest;
        }
    }

    let (size, mtime) = fingerprint(&stored);

    Ok(FileMeta {
        path: stored.to_string_lossy().into_owned(),
        name,
        kind: kind.to_string(),
        entries: stats.entries,
        header_line: stats.header_line,
        preamble_lines: stats.preamble_lines,
        size,
        mtime,
    })
}

// ---------------------------------------------------------------- 命令

#[tauri::command]
fn bootstrap(app: tauri::AppHandle, state: tauri::State<'_, Mutex<AppState>>) -> Bootstrap {
    let cfg: Config = read_json(config_path(&app));
    let mut st = state.lock().unwrap();
    st.clear();

    let mut stale = Vec::new();
    let mut notes = Vec::new();
    let mut restore = |slot: &str, meta: Option<FileMeta>| -> Option<FileMeta> {
        let meta = meta?;
        match std::fs::metadata(&meta.path) {
            Ok(md) => {
                let mtime = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                if md.len() != meta.size || mtime != meta.mtime {
                    stale.push(slot.to_string());
                }
                Some(meta)
            }
            // 文件被删/移走了：不再假装还在，交给用户重新选
            Err(_) => {
                notes.push(format!("上次导入的「{}」已找不到，请重新选择", meta.name));
                None
            }
        }
    };
    st.asa = restore(KIND_ASA, cfg.asa);
    st.imp = restore(KIND_IMP, cfg.imp);
    st.history = load_history(&app);
    persist(&app, &st);

    Bootstrap {
        asa: st.asa.clone(),
        imp: st.imp.clone(),
        history: st.history.clone(),
        stale,
        notes,
    }
}

/// 版本号（来自 tauri.conf.json，与安装包一致），首页底部展示用
#[tauri::command]
fn app_info(app: tauri::AppHandle) -> serde_json::Value {
    serde_json::json!({ "version": app.package_info().version.to_string() })
}

/// 打开 WebView 开发者工具（⌥⌘I）。留在这里是为了让用户能自己核对
/// 「这个程序确实没有发任何网络请求」——比口头承诺更有说服力。
#[tauri::command]
fn open_devtools(window: tauri::WebviewWindow) {
    window.open_devtools();
}

/// 文件指纹变了以后重新解析，刷新位点数量与表头信息
#[tauri::command]
fn refresh_meta(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
    kind: String,
) -> Result<Option<FileMeta>, String> {
    let mut st = state.lock().unwrap();
    let current = if kind == KIND_IMP {
        st.imp.clone()
    } else {
        st.asa.clone()
    };
    let Some(mut meta) = current else {
        return Ok(None);
    };

    let kind_str = if meta.kind == KIND_IMP { KIND_IMP } else { KIND_ASA };
    let mut sink: Vec<Hit> = Vec::new();
    let stats = scan_path(Path::new(&meta.path), kind_str, None, &mut sink)
        .map_err(|e| format!("{}：{e}", meta.name))?;

    meta.entries = stats.entries;
    meta.header_line = stats.header_line;
    meta.preamble_lines = stats.preamble_lines;
    let (size, mtime) = fingerprint(Path::new(&meta.path));
    meta.size = size;
    meta.mtime = mtime;

    if kind_str == KIND_IMP {
        st.imp = Some(meta.clone());
    } else {
        st.asa = Some(meta.clone());
    }
    st.cache.clear();
    persist(&app, &st);
    Ok(Some(meta))
}

#[tauri::command]
async fn pick_file(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
    slot: String,
) -> Result<Option<ImportResult>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog()
        .file()
        .set_title("选择 DNA 位点文件")
        .add_filter("位点数据 (.txt / .gz / .zip)", &["txt", "gz", "zip"])
        .pick_file(move |picked| {
            let _ = tx.send(picked);
        });

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(std::time::Duration::from_secs(600)).ok().flatten()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(fp) = picked else { return Ok(None) };
    let path = fp.into_path().map_err(|e| e.to_string())?;
    let hint = if slot == KIND_IMP { KIND_IMP } else { KIND_ASA };
    import_into(app, state, vec![path], Some(hint.to_string())).await.map(Some)
}

#[tauri::command]
async fn import_files(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
    paths: Vec<String>,
) -> Result<ImportResult, String> {
    let list: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    import_into(app, state, list, None).await
}

async fn import_into(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
    paths: Vec<PathBuf>,
    hint: Option<String>,
) -> Result<ImportResult, String> {
    if paths.is_empty() {
        return Err("没有选择任何文件".into());
    }

    // 并行解析，两份文件各自一条线程
    let cache_dir = app
        .path()
        .app_data_dir()
        .map(|d| d.join("files"))
        .unwrap_or_else(|_| std::env::temp_dir().join("dna-query-files"));
    let metas: Vec<Result<FileMeta, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = paths
            .iter()
            .map(|p| {
                let dir = cache_dir.as_path();
                scope.spawn(move || import_one(p, dir))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("解析线程异常退出".into())))
            .collect()
    });

    let mut notes: Vec<String> = Vec::new();
    let mut parsed: Vec<FileMeta> = Vec::new();
    for m in metas {
        match m {
            Ok(meta) => parsed.push(meta),
            Err(e) => notes.push(e),
        }
    }
    if parsed.is_empty() {
        return Err(notes.join("；"));
    }

    let mut st = state.lock().unwrap();
    for meta in parsed {
        let target = if meta.kind == KIND_IMP { KIND_IMP } else { KIND_ASA };
        let label = if target == KIND_IMP { "推算填充" } else { "芯片实测" };
        if let Some(h) = hint.as_deref() {
            if h != target {
                notes.push(format!(
                    "「{}」的内容看起来是{}文件，已自动放入对应位置",
                    meta.name, label
                ));
            }
        }

        // 数量级二次校验：万一哪天导出格式变了导致识别反了，这里能拦住，
        // 而不是静默把两份数据的可靠性标签对调。
        if let Some(note) = sanity_note(&meta.name, target, meta.entries) {
            notes.push(note);
        }

        let new_name = meta.name.clone();
        let replaced = if target == KIND_IMP {
            st.imp.replace(meta)
        } else {
            st.asa.replace(meta)
        };
        if let Some(old) = replaced {
            notes.push(format!(
                "同一位置只能放一份文件，「{}」已替换「{}」",
                new_name, old.name
            ));
        }
    }
    st.cache.clear();
    persist(&app, &st);

    Ok(ImportResult {
        asa: st.asa.clone(),
        imp: st.imp.clone(),
        notes,
    })
}

#[tauri::command]
fn remove_file(app: tauri::AppHandle, state: tauri::State<'_, Mutex<AppState>>, slot: String) -> ImportResult {
    let mut st = state.lock().unwrap();
    if slot == KIND_IMP {
        st.imp = None;
    } else {
        st.asa = None;
    }
    st.cache.clear();
    persist(&app, &st);
    ImportResult {
        asa: st.asa.clone(),
        imp: st.imp.clone(),
        notes: vec![],
    }
}

#[tauri::command]
async fn query(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
    text: String,
) -> Result<Report, String> {
    let started = Instant::now();
    let order = extract_rsids(&text);
    if order.is_empty() {
        return Err("这段文本里没有找到任何 rsid（形如 rs1801133）".into());
    }

    let (missing, asa_meta, imp_meta) = {
        let st = state.lock().unwrap();
        let missing: Vec<String> = order
            .iter()
            .filter(|r| !st.cache.contains_key(*r))
            .cloned()
            .collect();
        (missing, st.asa.clone(), st.imp.clone())
    };

    if !missing.is_empty() {
        let target: HashSet<String> = missing.iter().cloned().collect();
        let asa_p = asa_meta.as_ref().map(|m| PathBuf::from(&m.path));
        let imp_p = imp_meta.as_ref().map(|m| PathBuf::from(&m.path));
        let targets_for_scan = target.clone();

        let found = tauri::async_runtime::spawn_blocking(move || -> Result<Vec<Hit>, String> {
            let mut out: Vec<Hit> = Vec::new();
            if let Some(p) = asa_p {
                scan_path(&p, KIND_ASA, Some(&targets_for_scan), &mut out)?;
            }
            if let Some(p) = imp_p {
                scan_path(&p, KIND_IMP, Some(&targets_for_scan), &mut out)?;
            }
            Ok(out)
        })
        .await
        .map_err(|e| format!("扫描失败：{e}"))??;

        let mut grouped: HashMap<String, Vec<Hit>> = HashMap::new();
        for h in found {
            grouped.entry(h.rsid.clone()).or_default().push(h);
        }
        let mut st = state.lock().unwrap();
        for rsid in target {
            let hits = grouped.remove(&rsid).unwrap_or_default();
            st.cache.insert(rsid, hits);
        }
    }

    let (hits, loaded) = {
        let st = state.lock().unwrap();
        let hits: Vec<Hit> = order
            .iter()
            .flat_map(|r| st.cache.get(r).cloned().unwrap_or_default())
            .collect();
        let mut loaded = Vec::new();
        if st.asa.is_some() {
            loaded.push(KIND_ASA.to_string());
        }
        if st.imp.is_some() {
            loaded.push(KIND_IMP.to_string());
        }
        (hits, loaded)
    };

    let rows = build_rows(&order, &hits);
    let count = |s: &str| rows.iter().filter(|r| r.status == s).count();
    let report = Report {
        total: rows.len(),
        hit: count(ST_HIT),
        conflict: count(ST_CONFLICT),
        missing: count(ST_MISSING),
        notfound: count(ST_NOTFOUND),
        ai_text: format_ai_text(&rows),
        plain_text: format_plain_text(&rows),
        rows,
        elapsed_ms: started.elapsed().as_millis() as u64,
        loaded,
    };

    let entry = HistoryEntry {
        id: format!("{}", now_ms()),
        ts: now_ms(),
        text,
        total: report.total,
        hit: report.hit,
        report: Some(report.clone()),
    };
    if let Ok(mut st) = state.lock() {
        push_history(&app, &mut st, entry);
    }

    Ok(report)
}

/// 数量级二次校验：各色的芯片实测约 70 万位点、推算填充约 490 万。
/// 万一哪天导出格式变了导致类型识别反了，这里能拦住，而不是静默把两份数据的
/// 可靠性标签对调。
fn sanity_note(name: &str, kind: &str, entries: usize) -> Option<String> {
    let n = entries as u64;
    if kind == KIND_ASA && n > 2_000_000 {
        return Some(format!(
            "「{name}」被判为芯片实测，但有 {n} 个位点，量级更像推算填充——请确认两份文件有没有放反"
        ));
    }
    if kind == KIND_IMP && n < 2_000_000 {
        return Some(format!(
            "「{name}」被判为推算填充，但只有 {n} 个位点，量级更像芯片实测——请确认两份文件有没有放反"
        ));
    }
    None
}

// 白名单由 build.rs 扫描 ui/ 生成，见 build.rs 顶部说明
include!(concat!(env!("OUT_DIR"), "/allowed_hosts.rs"));

/// 取出 https URL 的域名部分（不含端口、路径）
fn https_host(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let end = rest
        .find(|c: char| c == '/' || c == '?' || c == '#')
        .unwrap_or(rest.len());
    let host = &rest[..end];
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    // 只放行 https、且域名出现在界面文件里的链接，
    // 避免这个命令被当成任意命令执行器
    let allowed = https_host(&url)
        .map(|h| ALLOWED_HOSTS.contains(&h))
        .unwrap_or(false);
    if !allowed {
        return Err("不支持的链接".into());
    }
    Command::new("open")
        .arg(&url)
        .spawn()
        .map_err(|_| "打不开浏览器".to_string())?;
    Ok(())
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    // 必须显式给 pbcopy 一个 UTF-8 locale：从 Finder 启动的 app 没有 LANG，
    // pbcopy 会按 MacRoman 解释 stdin，导致中文变成 "Áî±‰∫é" 这类乱码。
    let mut child = Command::new("pbcopy")
        .env("LANG", "en_US.UTF-8")
        .env("LC_ALL", "en_US.UTF-8")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("复制失败：{e}"))?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(text.as_bytes()).map_err(|e| format!("复制失败：{e}"))?;
    }
    child.wait().map_err(|e| format!("复制失败：{e}"))?;
    Ok(())
}

#[tauri::command]
fn get_history(state: tauri::State<'_, Mutex<AppState>>) -> Vec<HistoryEntry> {
    state.lock().map(|st| st.history.clone()).unwrap_or_default()
}

#[tauri::command]
fn clear_history(app: tauri::AppHandle, state: tauri::State<'_, Mutex<AppState>>) {
    if let Ok(mut st) = state.lock() {
        st.history.clear();
        write_json(history_path(&app), &st.history);
    }
}

#[tauri::command]
fn reset_all(app: tauri::AppHandle, state: tauri::State<'_, Mutex<AppState>>) -> ImportResult {
    let mut st = state.lock().unwrap();
    st.clear();
    persist(&app, &st);
    ImportResult {
        asa: None,
        imp: None,
        notes: vec![],
    }
}

#[tauri::command]
fn reveal_in_finder(path: String) {
    let _ = Command::new("open").arg("-R").arg(path).spawn();
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(AppState::default()))
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            pick_file,
            import_files,
            remove_file,
            query,
            copy_text,
            open_url,
            refresh_meta,
            open_devtools,
            app_info,
            get_history,
            clear_history,
            reset_all,
            reveal_in_finder
        ])
        .run(tauri::generate_context!())
        .expect("启动失败");
}

#[cfg(test)]
mod tests {
    use super::sanity_note;

    #[test]
    fn accepts_real_magnitudes() {
        assert!(sanity_note("a.asa.txt.gz", "asa", 715_206).is_none());
        assert!(sanity_note("a.Imp.txt.gz", "imp", 4_884_604).is_none());
    }

    #[test]
    fn flags_swapped_magnitudes() {
        // 实测的量级不该出现在推算槽里，反之亦然
        assert!(sanity_note("a", "asa", 4_884_604).is_some());
        assert!(sanity_note("a", "imp", 715_206).is_some());
    }

    #[test]
    fn boundary_is_not_flagged() {
        assert!(sanity_note("a", "asa", 2_000_000).is_none());
        assert!(sanity_note("a", "imp", 2_000_000).is_none());
    }
}
