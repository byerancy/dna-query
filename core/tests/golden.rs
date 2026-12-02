//! 用真实检测文件校验：与 R 脚本 + 独立 Python 实现的结果逐字比对。
//! 需要本机存在数据文件，默认忽略：cargo test --test golden -- --ignored --nocapture

use dna_core::*;
use std::collections::HashSet;
use std::path::PathBuf;

/// 真实数据目录由环境变量提供，仓库里不留任何本地路径。
/// 用法：DNA_DATA_DIR=/path/to/dna cargo test --test golden -- --ignored
fn base_dir() -> Option<PathBuf> {
    std::env::var("DNA_DATA_DIR").ok().map(PathBuf::from)
}

/// 按文件名里的标记找文件（.asa. / .Imp.），不写死样本编号——
/// 那位数字是用户在各色那边的样本号，公开仓库里不该出现。
fn find_one(dir: &PathBuf, needle: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().contains(needle))
                .unwrap_or(false)
        })
}

fn sample_text() -> String {
    "查一下 rs1801133、rs1801131、rs429358、rs7412、rs4680、rs6265、rs1799983、\
     rs662、rs4988235、rs1805007，还有 rs123456789"
        .to_string()
}

#[test]
#[ignore]
fn golden_against_real_files() {
    let Some(dir) = base_dir() else {
        eprintln!("跳过：未设置 DNA_DATA_DIR");
        return;
    };
    let (Some(asa), Some(imp)) = (find_one(&dir, ".asa."), find_one(&dir, ".Imp.")) else {
        eprintln!("跳过：目录里找不到 .asa. / .Imp. 文件");
        return;
    };
    if !asa.exists() || !imp.exists() {
        eprintln!("跳过：找不到真实数据文件");
        return;
    }

    // 1. 位点数与表头定位
    let mut sink = Vec::new();
    let a = scan_path(&asa, KIND_ASA, None, &mut sink).unwrap();
    let i = scan_path(&imp, KIND_IMP, None, &mut sink).unwrap();
    println!("asa entries={} header={} preamble={}", a.entries, a.header_line, a.preamble_lines);
    println!("imp entries={} header={} preamble={}", i.entries, i.header_line, i.preamble_lines);
    assert_eq!(a.header_line, 16);
    assert_eq!(a.preamble_lines, 15);
    assert_eq!(i.header_line, 18);
    assert_eq!(i.preamble_lines, 17);

    // 2. 提取与匹配
    let text = sample_text();
    let order = extract_rsids(&text);
    assert_eq!(
        order,
        vec![
            "rs1801133", "rs1801131", "rs429358", "rs7412", "rs4680", "rs6265",
            "rs1799983", "rs662", "rs4988235", "rs1805007", "rs123456789"
        ]
    );

    let targets: HashSet<String> = order.iter().cloned().collect();
    let mut hits = Vec::new();
    scan_path(&asa, KIND_ASA, Some(&targets), &mut hits).unwrap();
    scan_path(&imp, KIND_IMP, Some(&targets), &mut hits).unwrap();

    let rows = build_rows(&order, &hits);
    assert_eq!(rows.len(), 11);
    assert_eq!(rows.iter().filter(|r| r.status == ST_HIT).count(), 10);
    assert_eq!(rows.iter().filter(|r| r.status == ST_NOTFOUND).count(), 1);

    let expect = [
        ("rs1801133", "AA"),
        ("rs1801131", "TT"),
        ("rs429358", "CC"),
        ("rs7412", "CC"),
        ("rs4680", "GG"),
        ("rs6265", "TC"),
        ("rs1799983", "GG"),
        ("rs662", "TC"),
        ("rs4988235", "GG"),
        ("rs1805007", "CC"),
    ];
    for (rsid, gt) in expect {
        let row = rows.iter().find(|r| r.rsid == rsid).unwrap();
        assert_eq!(row.effective, gt, "{rsid} 基因型不符");
        assert_eq!(row.hits[0].source, KIND_ASA, "{rsid} 应来自芯片实测");
    }

    // 3. 载荷与 R 的 write_clip 输出逐字一致（前缀换成更完整的说明，并加了来源标注）
    // 每条后面带来源标注（实测 / 推算），与 format_ai_text 的现行输出一致
    let body = "rs1801133=AA（实测）;rs1801131=TT（实测）;rs429358=CC（实测）;\
                rs7412=CC（实测）;rs4680=GG（实测）;rs6265=TC（实测）;\
                rs1799983=GG（实测）;rs662=TC（实测）;rs4988235=GG（实测）;\
                rs1805007=CC（实测）";
    let text = format_ai_text(&rows);
    assert!(text.starts_with(AI_PREFIX));
    assert!(text.contains(&format!("{AI_PREFIX}{body}")), "载荷格式应与 R 一致");
    assert!(text.ends_with(body), "这批位点全来自芯片实测，末尾不应有补充说明");

    // 4. 纯列表
    let plain = format_plain_text(&rows);
    assert_eq!(plain.lines().count(), 10);
    assert!(plain.starts_with("rs1801133=AA"));
    println!("\n--- 复制给 AI 的内容 ---\n{}", format_ai_text(&rows));
}
