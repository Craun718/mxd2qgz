//! Synthetic OLE streams exercise the CLI, not the MXD serialization format.
use std::ffi::OsStr;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "mxd2qgz-cli-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        let fixture = Self(root);
        let mut document = cfb::create(fixture.path("地图.mxd")).unwrap();
        let bytes: Vec<_> = "地图😀图层\0"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        document
            .create_stream("/Maps")
            .unwrap()
            .write_all(&bytes)
            .unwrap();
        fixture
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_mxd2qgz"))
            .current_dir(&self.0)
            .args(args.iter().map(OsStr::new))
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn success(output: Output) -> String {
    assert!(output.status.success(), "{:?}", output);
    String::from_utf8(output.stdout).unwrap()
}

fn failure(output: Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("error: "), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    stderr
}

#[test]
fn reads_synthetic_streams_through_documented_commands() {
    let fixture = Fixture::new();
    assert!(success(fixture.run(&["inspect", "地图.mxd"])).contains("/Maps"));
    assert!(success(fixture.run(&["strings", "地图.mxd"])).contains("0x00000000  地图😀图层"));
    assert!(
        success(fixture.run(&["hex", "地图.mxd", "/Maps", "0x0", "2"]))
            .contains("0x00000000  30 57")
    );
    assert_eq!(
        success(fixture.run(&["compare", "地图.mxd", "地图.mxd", "/Maps"])),
        "Stream /Maps: 14 vs 14 bytes\n"
    );
    success(fixture.run(&["extract", "地图.mxd", "/Maps", "maps.bin"]));
    let expected: Vec<_> = "地图😀图层\0"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    assert_eq!(std::fs::read(fixture.path("maps.bin")).unwrap(), expected);
    failure(fixture.run(&["extract", "地图.mxd", "/Maps", "maps.bin"]));
    assert_eq!(std::fs::read(fixture.path("maps.bin")).unwrap(), expected);
}

#[test]
fn rejects_invalid_arguments_missing_streams_and_out_of_bounds_ranges() {
    let fixture = Fixture::new();
    for args in [
        vec![],
        vec!["convert", "地图.mxd"],
        vec!["inspect", "地图.mxd", "extra"],
        vec!["hex", "地图.mxd", "/Maps", "0"],
        vec!["compare", "地图.mxd"],
        vec!["extract", "地图.mxd", "/Maps"],
    ] {
        assert!(failure(fixture.run(&args)).contains("usage:"));
    }
    for (offset, length) in [
        ("-1", "1"),
        ("0x", "1"),
        ("0", "999999999999999999999999999999999999"),
        ("14", "1"),
        ("15", "0"),
    ] {
        failure(fixture.run(&["hex", "地图.mxd", "/Maps", offset, length]));
    }
    assert_eq!(
        success(fixture.run(&["hex", "地图.mxd", "/Maps", "14", "0"])),
        ""
    );
    failure(fixture.run(&["hex", "地图.mxd", "/Missing", "0", "1"]));
    failure(fixture.run(&["extract", "地图.mxd", "/Missing", "missing.bin"]));
    assert!(!fixture.path("missing.bin").exists());
    failure(fixture.run(&["inspect", "missing.mxd"]));
}

#[test]
fn rejects_truncated_ole_containers_without_panicking() {
    let fixture = Fixture::new();
    let original = std::fs::read(fixture.path("地图.mxd")).unwrap();
    for length in [0, 1, 8, 64, 511] {
        std::fs::write(fixture.path("truncated.mxd"), &original[..length]).unwrap();
        failure(fixture.run(&["inspect", "truncated.mxd"]));
        failure(fixture.run(&["strings", "truncated.mxd"]));
    }
}

/// 构造显式 10.1 已确认前缀布局的合成 `/Maps` 字节；与单元测试的构造
/// 依据相同（AfCore String 布局、版本 51、版本 6 PCS 体），集成测试与
/// 库内测试无法互相引用，按同一证据独立构造。
fn maps_stream_10_1() -> Vec<u8> {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;

    /// AfCore String::Write 布局：u32 字节长度前缀 + 含终止零的 UTF-16LE。
    fn encoded(text: &str) -> Vec<u8> {
        let payload: Vec<_> = text
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
        bytes.extend(payload);
        bytes
    }

    let wkt = "PROJCS[\"CGCS2000_3_Degree_GK_Zone_37\",AUTHORITY[\"EPSG\",\"4490\"]]";
    let mut bytes = 1_i32.to_le_bytes().to_vec(); // 数据框数量候选
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(0x2a_u32.to_le_bytes()); // 首对象头键
    bytes.extend(51_u16.to_le_bytes()); // Map 架构版本
    bytes.extend(encoded("新建数据框"));
    bytes.extend(encoded("")); // 第二名称：6 字节空名称模式
    bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(0x1e_u32.to_le_bytes()); // PCS 对象头键
    bytes.extend(6_u16.to_le_bytes()); // PCS 保存版本
    bytes.extend((wkt.len() as u32).to_le_bytes());
    bytes.extend(wkt.as_bytes());
    for _ in 0..4 {
        bytes.extend(0_u32.to_le_bytes()); // 空域字符串
    }
    bytes.push(0x00); // 垂向域标志
    bytes.extend(0x0001_u16.to_le_bytes()); // 精度标志
    for value in [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 0.001, 0.001, 0.001] {
        bytes.extend(value.to_le_bytes()); // 7+3 个 double（语义未确认）
    }
    // 后缀链（与样本同构的最小完整链；样本值见证据文档）：
    bytes.extend(0_i32.to_le_bytes()); // 图层列表计数 0
    bytes.extend((-1_i32).to_le_bytes()); // 活动图层索引（样本 -1）
    bytes.extend([0_u8; 16]); // 基本图形层：空标记
    bytes.extend(0_i32.to_le_bytes()); // MapSurround 计数（样本 0）
    for value in [37392944.284_f64, 2520083.2851, 37394230.529, 2520951.8351] {
        bytes.extend(value.to_le_bytes()); // WKSEnvelope（样本值）
    }
    bytes.extend(9_i32.to_le_bytes()); // 两个 int32（样本 9、9）
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend([0_u8; 16]); // IEnvelope：空标记
    bytes.extend(0_i32.to_le_bytes()); // 书签计数（样本 0）
    bytes.extend_from_slice(&[0xaa, 0xbb, 0xcc]); // 书签循环之后的未知尾部
    bytes
}

/// 在 Fixture 临时目录创建仅含一个数据流的 OLE 容器（Fixture Drop 时清理）。
fn stream_fixture(root: &std::path::Path, name: &str, stream: &[u8]) -> std::path::PathBuf {
    stream_fixture_with_version(root, name, stream, None)
}

/// 创建含 /Maps 与可选 /Version 数据流的 OLE 容器。
fn stream_fixture_with_version(
    root: &std::path::Path,
    name: &str,
    maps: &[u8],
    version: Option<&[u8]>,
) -> std::path::PathBuf {
    let path = root.join(name);
    let mut document = cfb::create(&path).unwrap();
    document
        .create_stream("/Maps")
        .unwrap()
        .write_all(maps)
        .unwrap();
    if let Some(bytes) = version {
        document
            .create_stream("/Version")
            .unwrap()
            .write_all(bytes)
            .unwrap();
    }
    path
}

#[test]
fn parse_reports_confirmed_fields_with_diagnostics_on_synthetic_maps() {
    // 合成流不含 /Version 数据流：parse 应输出候选缺失诊断而不失败。
    let fixture = Fixture::new();
    let path = stream_fixture(&fixture.0, "正常.mxd", &maps_stream_10_1());
    let output = success(fixture.run(&["parse", path.file_name().unwrap().to_str().unwrap()]));
    assert!(output.contains("Frame count candidate: 1"), "{output}");
    assert!(output.contains("新建数据框"), "{output}");
    assert!(output.contains("PROJCS["), "{output}");
    assert!(output.contains("Unknown: stream=/Maps"), "{output}");
    // /Version 缺失：按 version 命令同样的诊断措辞输出，parse 不失败。
    assert!(output.contains("Version candidate:"), "{output}");
    assert!(output.contains("无法读取"), "{output}");
    assert!(output.contains("/Version"), "{output}");
    // 后缀链输出：图层列表、活动索引与显示范围（候选观察）。
    assert!(output.contains("Layer count candidate: 0"), "{output}");
    assert!(output.contains("Active layer index: -1"), "{output}");
    assert!(output.contains("Extent: xmin=37392944.284"), "{output}");
    assert!(output.contains("Note: "), "{output}");

    // 异常输入：数量为负时返回明确错误。
    let bad = stream_fixture(&fixture.0, "负数.mxd", &(-1_i32).to_le_bytes().to_vec());
    let stderr = failure(fixture.run(&["parse", bad.file_name().unwrap().to_str().unwrap()]));
    assert!(stderr.contains("error:"), "{stderr}");
}

#[test]
fn parse_merges_version_candidates_into_report() {
    // /Version 命中已知三元组（10.1/19 → 保存索引 5）：parse 输出并入全部
    // 候选字段（与 version 命令同一识别逻辑），全部为候选，未经验证。
    let fixture = Fixture::new();
    let version =
        mxd2qgz::version::version_stream::write_arcmap_header_10_1(5, "10.1", Some(42)).unwrap();
    let path = stream_fixture_with_version(
        &fixture.0,
        "带版本.mxd",
        &maps_stream_10_1(),
        Some(&version),
    );
    let output = success(fixture.run(&["parse", path.file_name().unwrap().to_str().unwrap()]));
    assert!(output.contains("Version candidate: \"10.1\""), "{output}");
    assert!(
        output.contains("Version branch: ArcMap 10.1 头部规则匹配候选"),
        "{output}"
    );
    assert!(
        output.contains("Version compatibility short: 19"),
        "{output}"
    );
    assert!(output.contains("Version object count: 42"), "{output}");
    assert!(
        output.contains("Version save index candidate: 5"),
        "{output}"
    );
    assert!(output.contains("Version remaining bytes: 0"), "{output}");
    assert!(output.contains("Version note: "), "{output}");

    // /Version 存在但两种布局都无法识别：输出识别失败诊断，parse 仍成功。
    let broken = stream_fixture_with_version(
        &fixture.0,
        "坏版本.mxd",
        &maps_stream_10_1(),
        Some(&[0xff; 32]),
    );
    let output = success(fixture.run(&["parse", broken.file_name().unwrap().to_str().unwrap()]));
    assert!(output.contains("Version candidate: 识别失败"), "{output}");
    assert!(output.contains("Frame count candidate: 1"), "{output}");
}

#[test]
fn parse_reports_metadata_without_losing_map_output() {
    let fixture = Fixture::new();
    let mut valid = 3_u16.to_le_bytes().to_vec();
    let empty_string = [2, 0, 0, 0, 0, 0];
    valid.extend(empty_string.repeat(6));
    valid.extend(0_u32.to_le_bytes());
    valid.extend(empty_string.repeat(4));
    valid.extend([0; 24]);
    valid.extend(1_u32.to_le_bytes());
    for (name, metadata, note) in [
        (
            "metadata-v3.mxd",
            valid.as_slice(),
            "/Metadata：对象版本 3；相对路径标志 启用",
        ),
        (
            "metadata-truncated.mxd",
            &valid[..valid.len() - 1],
            "无法解析 /Metadata：",
        ),
    ] {
        let path = stream_fixture(&fixture.0, name, &maps_stream_10_1());
        let mut document = cfb::open_rw(path).unwrap();
        document
            .create_stream("/Metadata")
            .unwrap()
            .write_all(metadata)
            .unwrap();
        drop(document);
        let output = success(fixture.run(&["parse", name]));
        assert!(output.contains(note), "{output}");
        assert!(output.contains("Frame count candidate: 1"), "{output}");
    }
}

#[test]
fn metadata_open_failure_does_not_fail_parse_or_convert() {
    let fixture = Fixture::new();
    let path = stream_fixture(&fixture.0, "metadata-storage.mxd", &maps_stream_10_1());
    let mut document = cfb::open_rw(&path).unwrap();
    document.create_storage("/Metadata").unwrap();
    drop(document);
    let name = path.file_name().unwrap().to_str().unwrap();

    let output = success(fixture.run(&["parse", name]));
    assert!(output.contains("无法打开 /Metadata："), "{output}");
    assert!(output.contains("Frame count candidate: 1"), "{output}");

    // convert 只把同一错误转为诊断，仍应生成工程并保留动态文本标签。
    let output = success(fixture.run(&["convert", name, "metadata-open-failure.qgs"]));
    assert!(
        output.contains("Wrote metadata-open-failure.qgs"),
        "{output}"
    );
    assert!(output.contains("无法打开 /Metadata："), "{output}");
    assert!(output.contains("document 动态文本保留原标签"), "{output}");
    assert!(fixture.path("metadata-open-failure.qgs").is_file());
}

#[test]
fn convert_writes_qgs_and_qgz_from_synthetic_maps() {
    let fixture = Fixture::new();
    let path = stream_fixture(&fixture.0, "转换.mxd", &maps_stream_10_1());
    let name = path.file_name().unwrap().to_str().unwrap();
    let output = success(fixture.run(&["convert", name, "out.qgz"]));
    assert!(output.contains("Wrote out.qgz"), "{output}");
    assert!(fixture.path("out.qgz").is_file());
    // 默认禁止覆盖；--overwrite 才替换。
    failure(fixture.run(&["convert", name, "out.qgz"]));
    success(fixture.run(&["convert", name, "out.qgz", "--overwrite"]));
    success(fixture.run(&["convert", name, "out.qgs", "--overwrite"]));
    assert!(fixture.path("out.qgs").is_file());
    // 参数错误返回 usage。
    for args in [
        vec!["convert", name],
        vec!["convert", name, "out.qgz", "--unknown"],
        vec!["convert", name, "out.qgz", "--overwrite", "extra"],
        vec!["convert", name, "out.qgz", "--frame"],
        vec!["convert", name, "out.qgz", "--frame", "index:"],
        vec!["convert", name, "out.qgz", "--frame", "index:-1"],
        vec!["convert", name, "out.qgz", "--frame", "second"],
        vec![
            "convert", name, "out.qgz", "--frame", "first", "--frame", "first",
        ],
    ] {
        assert!(failure(fixture.run(&args)).contains("usage:"));
    }
    // 单框工程：三种合法 --frame 写法都成功；越界与名称不匹配明确失败。
    success(fixture.run(&["convert", name, "first.qgz", "--frame", "first"]));
    success(fixture.run(&["convert", name, "index.qgz", "--frame", "index:0"]));
    assert!(
        failure(fixture.run(&["convert", name, "bad.qgz", "--frame", "index:1"]))
            .contains("合法范围为 0..1"),
    );
    assert!(
        failure(fixture.run(&["convert", name, "bad.qgz", "--frame", "name:不存在"]))
            .contains("可用框名"),
    );
    assert!(!fixture.path("bad.qgz").exists());
}

/// 端到端：合成 MXD → convert → QGIS API 读取。验证 ESRI WKT 坐标系被 QGIS
/// 解析为声明的 EPSG 代码。需要本机 QGIS Python API，默认忽略。
#[test]
#[ignore = "需要 QGIS Python API；运行 cargo test --test cli convert_qgis_api -- --ignored --nocapture"]
fn convert_qgis_api_reads_crs_from_esri_wkt() {
    let fixture = Fixture::new();
    let path = stream_fixture(&fixture.0, "坐标.mxd", &maps_stream_10_1());
    let name = path.file_name().unwrap().to_str().unwrap();
    success(fixture.run(&["convert", name, "crs.qgz"]));
    let script = fixture.path("check.py");
    std::fs::write(
        &script,
        "import sys\nfrom qgis.core import QgsApplication, QgsProject\napp = QgsApplication([], False)\napp.initQgis()\np = QgsProject()\nassert p.read(sys.argv[1]), p.error()\nprint(p.crs().authid())\napp.exitQgis()\n",
    )
    .unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(fixture.path("crs.qgz"))
        .env("QT_QPA_PLATFORM", "offscreen")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "EPSG:4490");
}

#[test]
fn convert_rejects_unverified_std_font_code_page_arguments() {
    let fixture = Fixture::new();
    let base = ["convert", "missing.mxd", "out.qgs", "--std-font-code-page"];
    for extra in [vec![], vec!["0"], vec!["GBK"], vec!["932"], vec!["54936"]] {
        let args: Vec<_> = base.into_iter().chain(extra).collect();
        let error = failure(fixture.run(&args));
        assert!(error.contains("--std-font-code-page"), "{error}");
    }
    let duplicate: Vec<_> = base
        .into_iter()
        .chain(["936", "--std-font-code-page", "1252"])
        .collect();
    assert!(failure(fixture.run(&duplicate)).contains("usage:"));
    assert!(!fixture.path("out.qgs").exists());
}

#[test]
fn convert_applies_saved_std_font_code_page_to_label_and_layout() {
    let fixture = Fixture::new();
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/samples/测试底图.mxd");
    for (code_page, song, deng) in [
        (None, None, None),
        (Some("936"), Some("宋体"), Some("等线")),
        (Some("1252"), Some("ËÎÌå"), Some("µÈÏß")),
    ] {
        let mut args = vec!["convert", sample, "font.qgs", "--overwrite"];
        if let Some(code_page) = code_page {
            args.extend(["--std-font-code-page", code_page]);
        }
        let notes = success(fixture.run(&args));
        assert_eq!(
            notes.contains("[font-name-unavailable]"),
            code_page.is_none()
        );
        assert_eq!(
            notes.contains("[layout-text-font-name-unavailable]"),
            code_page.is_none()
        );
        let xml = std::fs::read_to_string(fixture.path("font.qgs")).unwrap();
        let document = roxmltree::Document::parse(&xml).unwrap();
        let families = |ancestor| {
            document
                .descendants()
                .filter(|node| node.has_tag_name("text-style"))
                .filter(|node| node.ancestors().any(|node| node.has_tag_name(ancestor)))
                .map(|node| node.attribute("fontFamily"))
                .collect::<Vec<_>>()
        };
        assert_eq!(families("labeling"), [song]);
        assert_eq!(families("Layouts"), [song, song, song, deng, song]);
    }
}
