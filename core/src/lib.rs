//! DNA 位点查询的核心逻辑（无 GUI 依赖，便于单测）。
//!
//! 行为对齐 R 脚本 fetch_gene.R：
//! 1. 从任意文本中提取 `rs\d+`；
//! 2. 跳过文件开头的声明区，按 `#rsid` 表头定位列（不再硬编码 skip = 15/17）；
//! 3. 丢弃 `genotype == "--"` 的记录；
//! 4. 输出 `rsid=genotype;...` 并附带相同前缀声明。

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Cursor, Read};
use std::path::Path;

pub const KIND_ASA: &str = "asa";
pub const KIND_IMP: &str = "imp";

pub const ST_HIT: &str = "hit";
pub const ST_CONFLICT: &str = "conflict";
pub const ST_MISSING: &str = "missing";
pub const ST_NOTFOUND: &str = "notfound";

pub const AI_PREFIX: &str = "\
以下是我的基因检测位点结果，请据此判断我的遗传状态。

数据说明：
1. 来源为消费级基因检测（各色 DNA），参考基因组 GRCh37/hg19。基因型按机构原始文件给出（链方向见该文件的说明区）。
2. 格式为 rsid=基因型（来源），分号分隔。每个位点后都标注了来源：（实测）为芯片直接检出，可靠性高；（推算）为 imputation 统计推断，可靠性较低，请谨慎采纳。
3. 没有列出的位点，可能是机构未检测，也可能是检出质量不足（原始文件标记为 --），不代表不存在变异。

";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hit {
    pub rsid: String,
    pub genotype: String,
    pub chrom: String,
    pub pos: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub rsid: String,
    pub status: String,
    pub hits: Vec<Hit>,
    /// 最终报告给 AI 的基因型：优先实测，其次推算；为空表示不可用。
    pub effective: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanStats {
    /// 有效数据行数（合法 rsid + 完整基因型列）
    pub entries: usize,
    /// 表头所在行号（1 起）
    pub header_line: usize,
    /// 表头前被跳过的声明行数
    pub preamble_lines: usize,
}

// ---------------------------------------------------------------- rsid 提取

/// 从任意文本里提取 rsid，保持首次出现顺序并去重。
///
/// 与 R 的 `str_extract_all("rs[0-9]+")` 相比有两处收紧/放宽：
/// - 大小写不敏感（AI 常写 RS4680），统一归一化成小写；
/// - 左侧不能紧贴字母或数字，避免 "hers123"、"ARS99" 这类误匹配。
pub fn extract_rsids(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut i = 0usize;
    while i + 2 < b.len() {
        let is_r = b[i] == b'r' || b[i] == b'R';
        let is_s = b[i + 1] == b's' || b[i + 1] == b'S';
        if is_r && is_s && b[i + 2].is_ascii_digit() {
            let glued = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
            if !glued {
                let mut j = i + 2;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                let token = format!("rs{}", &text[i + 2..j]);
                if seen.insert(token.clone()) {
                    out.push(token);
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

// ---------------------------------------------------------------- 文件类型

/// 依据文件头声明判定是芯片实测（asa）还是推算填充（imp）。
pub fn detect_kind(preamble: &str, filename: &str) -> &'static str {
    let p = preamble.to_ascii_lowercase();
    if p.contains("imputation") || p.contains("imputed") {
        return KIND_IMP;
    }
    if p.contains("illumina") || p.contains("sequencing technology") {
        return KIND_ASA;
    }
    let f = filename.to_ascii_lowercase();
    if f.contains(".imp") || f.contains("_imp") || f.contains("-imp") || f.contains("imp.") {
        return KIND_IMP;
    }
    KIND_ASA
}

// ---------------------------------------------------------------- 扫描解析

/// 解析 `#rsid ...` 表头，返回四个逻辑列在行里的下标。
///
/// 数据行只取前 4 个字段（`fields: [&[u8]; 4]`），所以列索引 ≥ 4 就取不到值。
/// 表头认得出四列、却有一列在第 5 个字段之后时必须报错——若沿用默认下标硬扫，
/// 每一行都会被跳过，结果就是「0 个位点」，用户永远不知道是格式不支持。
fn parse_header(line: &[u8]) -> Result<[usize; 4], String> {
    let mut cols = [0usize, 1, 2, 3];
    let mut found = [false; 4];
    for (idx, field) in line.split(|&c| c == b'\t').enumerate() {
        let name = String::from_utf8_lossy(field).trim().trim_start_matches('#').to_ascii_lowercase();
        let slot = match name.as_str() {
            "rsid" | "rs" | "snp" => Some(0),
            "chr" | "chrom" | "chromosome" => Some(1),
            "position" | "pos" | "bp" => Some(2),
            "genotype" | "gt" | "genotypes" => Some(3),
            _ => None,
        };
        if let Some(s) = slot {
            cols[s] = idx;
            found[s] = true;
        }
    }
    if found.iter().all(|f| *f) {
        const NAMES: [&str; 4] = ["rsid", "chr", "position", "genotype"];
        for (slot, &idx) in cols.iter().enumerate() {
            if idx >= 4 {
                return Err(format!(
                    "表头格式不支持：{} 位于第 {} 列，只支持前 4 列",
                    NAMES[slot],
                    idx + 1
                ));
            }
        }
        Ok(cols)
    } else {
        Ok([0, 1, 2, 3])
    }
}

fn is_rsid(b: &[u8]) -> bool {
    b.len() >= 3 && b[0] == b'r' && b[1] == b's' && b[2..].iter().all(|c| c.is_ascii_digit())
}

fn is_callable(gt: &str) -> bool {
    !matches!(gt, "" | "--" | "." | ".." | "NA" | "N/A")
}

/// 流式扫描一个位点文件。
///
/// * 自动跳过开头的声明区，遇到 `#rsid` 表头才开始解析；
/// * `targets` 为 `None` 时只统计行数（导入时用来展示位点数），不产出命中。
pub fn scan<R: BufRead>(
    mut reader: R,
    source: &str,
    targets: Option<&HashSet<String>>,
    out: &mut Vec<Hit>,
) -> io::Result<ScanStats> {
    let mut buf: Vec<u8> = Vec::with_capacity(256);
    let mut lineno = 0usize;
    let mut cols: Option<[usize; 4]> = None;
    let mut header_line = 0usize;
    let mut entries = 0usize;

    loop {
        buf.clear();
        if reader.read_until(b'\n', &mut buf)? == 0 {
            break;
        }
        lineno += 1;
        let mut line: &[u8] = &buf;
        while let Some(&c) = line.last() {
            if c == b'\n' || c == b'\r' {
                line = &line[..line.len() - 1];
            } else {
                break;
            }
        }
        if line.is_empty() {
            continue;
        }

        match cols {
            None => {
                let trimmed = line
                    .iter()
                    .position(|&c| c != b'#' && c != b' ')
                    .map(|i| &line[i..])
                    .unwrap_or(&[]);
                if trimmed.len() >= 4 && trimmed[..4].eq_ignore_ascii_case(b"rsid") {
                    cols = Some(
                        parse_header(line)
                            .map_err(|msg| io::Error::new(io::ErrorKind::InvalidData, msg))?,
                    );
                    header_line = lineno;
                }
                continue;
            }
            Some(c) => {
                let mut fields: [&[u8]; 4] = [&[]; 4];
                let mut n = 0usize;
                for f in line.split(|&b| b == b'\t') {
                    if n == 4 {
                        n += 1;
                        break;
                    }
                    fields[n] = f;
                    n += 1;
                }
                if n < 4 || c.iter().any(|&i| i >= 4) {
                    continue;
                }
                let rsid_raw = fields[c[0]];
                if !is_rsid(rsid_raw) {
                    continue;
                }
                let genotype = String::from_utf8_lossy(fields[c[3]]).trim().to_string();
                if genotype.is_empty() {
                    continue;
                }
                entries += 1;
                if let Some(t) = targets {
                    let rsid = std::str::from_utf8(rsid_raw).unwrap_or("");
                    if !t.contains(rsid) {
                        continue;
                    }
                    out.push(Hit {
                        rsid: rsid.to_string(),
                        genotype,
                        chrom: String::from_utf8_lossy(fields[c[1]]).trim().to_string(),
                        pos: String::from_utf8_lossy(fields[c[2]]).trim().to_string(),
                        source: source.to_string(),
                    });
                }
            }
        }
    }

    if cols.is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "文件里找不到 #rsid 表头行，可能不是各色 DNA 的位点文件",
        ));
    }

    Ok(ScanStats {
        entries,
        header_line,
        preamble_lines: header_line.saturating_sub(1),
    })
}

fn open_stream(path: &Path) -> Result<Box<dyn BufRead>, String> {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let file = File::open(path).map_err(|e| {
        if e.kind() == io::ErrorKind::PermissionDenied {
            "系统拒绝了文件访问权限：请在「系统设置 → 隐私与安全性 → 文件与文件夹」里允许本应用访问".to_string()
        } else {
            format!("打不开文件：{e}")
        }
    })?;

    if name.ends_with(".zip") {
        let mut archive =
            zip::ZipArchive::new(file).map_err(|e| format!("不是有效的 zip：{e}"))?;
        let mut target: Option<(usize, bool)> = None;
        for i in 0..archive.len() {
            let entry_name = {
                let f = archive.by_index(i).map_err(|e| format!("读取压缩包失败：{e}"))?;
                f.name().to_ascii_lowercase()
            };
            if entry_name.ends_with(".txt.gz") {
                target = Some((i, true));
                break;
            }
            if entry_name.ends_with(".txt") {
                target = Some((i, false));
                break;
            }
        }
        let (idx, nested_gz) = target.ok_or_else(|| "压缩包里没有找到 .txt 位点文件".to_string())?;
        let mut entry = archive
            .by_index(idx)
            .map_err(|e| format!("读取压缩包失败：{e}"))?;
        let mut data = Vec::with_capacity(entry.size() as usize);
        entry
            .read_to_end(&mut data)
            .map_err(|e| format!("解压失败：{e}"))?;
        return Ok(if nested_gz {
            Box::new(BufReader::with_capacity(1 << 20, flate2::read::MultiGzDecoder::new(Cursor::new(data))))
        } else {
            Box::new(Cursor::new(data))
        });
    }

    if name.ends_with(".gz") {
        return Ok(Box::new(BufReader::with_capacity(
            1 << 20,
            flate2::read::MultiGzDecoder::new(file),
        )));
    }

    Ok(Box::new(BufReader::with_capacity(1 << 20, file)))
}

pub fn scan_path(
    path: &Path,
    source: &str,
    targets: Option<&HashSet<String>>,
    out: &mut Vec<Hit>,
) -> Result<ScanStats, String> {
    let mut reader = open_stream(path)?;
    scan(&mut reader, source, targets, out).map_err(|e| e.to_string())
}

/// 读取文件开头的一段文本，用于判断文件类型（会自动解压）。
pub fn read_preamble(path: &Path, max: usize) -> Result<String, String> {
    let mut reader = open_stream(path)?;
    let mut buf = vec![0u8; max];
    let mut filled = 0usize;
    while filled < max {
        match reader.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("读取失败：{e}")),
        }
    }
    buf.truncate(filled);
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

// ---------------------------------------------------------------- 结果归类

pub fn build_rows(order: &[String], hits: &[Hit]) -> Vec<Row> {
    let mut grouped: HashMap<&str, Vec<&Hit>> = HashMap::new();
    for h in hits {
        grouped.entry(h.rsid.as_str()).or_default().push(h);
    }

    order
        .iter()
        .map(|rsid| {
            let mut hs: Vec<Hit> = grouped
                .get(rsid.as_str())
                .map(|v| v.iter().map(|h| (*h).clone()).collect())
                .unwrap_or_default();
            // 实测（asa）排在推算（imp）前面
            hs.sort_by_key(|h| if h.source == KIND_ASA { 0u8 } else { 1u8 });

            // 同一来源出现重复行时只保留一条：优先可用的基因型
            let mut deduped: Vec<Hit> = Vec::with_capacity(2);
            for h in hs {
                match deduped.iter_mut().find(|p| p.source == h.source) {
                    Some(prev) => {
                        if !is_callable(&prev.genotype) && is_callable(&h.genotype) {
                            *prev = h;
                        }
                    }
                    None => deduped.push(h),
                }
            }
            let hs = deduped;

            let usable: Vec<&Hit> = hs.iter().filter(|h| is_callable(&h.genotype)).collect();
            let (status, effective) = if hs.is_empty() {
                (ST_NOTFOUND, String::new())
            } else if usable.is_empty() {
                (ST_MISSING, String::new())
            } else {
                let first = usable[0].genotype.clone();
                let distinct = usable.iter().any(|h| h.genotype != first);
                (if distinct { ST_CONFLICT } else { ST_HIT }, first)
            };

            Row {
                rsid: rsid.clone(),
                status: status.to_string(),
                hits: hs,
                effective,
            }
        })
        .collect()
}

/// 该位点是否有可用的芯片实测结果（有则是实测，否则是推算）
fn is_measured(r: &Row) -> bool {
    r.hits
        .iter()
        .any(|h| h.source == KIND_ASA && is_callable(&h.genotype))
}

/// 生成给 AI 的完整文本：说明 + `rsid=genotype;...` + 推算/缺失补充说明。
pub fn format_ai_text(rows: &[Row]) -> String {
    let body = rows
        .iter()
        .filter(|r| !r.effective.is_empty())
        .map(|r| {
            let src = if is_measured(r) { "实测" } else { "推算" };
            format!("{}={}（{}）", r.rsid, r.effective, src)
        })
        .collect::<Vec<_>>()
        .join(";");

    // 没有任何可用位点时，不产出带声明头的空文本——否则「复制」会给出
    // 一段只有说明、没有数据的文字，比什么都不给更容易误导。
    if body.is_empty() {
        return String::new();
    }

    let mut out = format!("{AI_PREFIX}{body}");

    let missing: Vec<&str> = rows
        .iter()
        .filter(|r| r.status == ST_MISSING)
        .map(|r| r.rsid.as_str())
        .collect();
    if !missing.is_empty() {
        out.push_str(&format!(
            "\n检出质量不足、未纳入结果：{}",
            missing.join("、")
        ));
    }

    out
}

pub fn format_plain_text(rows: &[Row]) -> String {
    rows.iter()
        .filter(|r| !r.effective.is_empty())
        .map(|r| {
            let src = if is_measured(r) { "实测" } else { "推算" };
            format!("{}={}\t{}", r.rsid, r.effective, src)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
