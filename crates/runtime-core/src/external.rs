use crate::types::ServiceProfile;
use serde_json::Value;
#[cfg(windows)]
use std::path::{Path, PathBuf};

pub fn local_port(profile: &ServiceProfile) -> Result<u16, String> {
    let url = crate::http::endpoint(profile, "/health")?;
    crate::network::management_host(&url)?;
    url.port_or_known_default()
        .ok_or_else(|| "服务端口无效".into())
}

/// Read the native LISTEN owner table; errors never become an empty owner set.
#[cfg(windows)]
pub fn listener_ids(profile: &ServiceProfile) -> Result<Vec<u32>, String> {
    platform::listening_ids(local_port(profile)?)
}

#[cfg(windows)]
fn same_path(a: &Path, b: &Path) -> bool {
    match (dunce::canonicalize(a), dunce::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

#[cfg(windows)]
fn validate_venv_base(selected: &Path, image: &Path) -> Result<(), String> {
    let scripts = selected.parent().ok_or("venv Python 路径无效")?;
    if selected
        .file_name()
        .and_then(|v| v.to_str())
        .is_none_or(|v| !v.eq_ignore_ascii_case("python.exe"))
        || scripts
            .file_name()
            .and_then(|v| v.to_str())
            .is_none_or(|v| !v.eq_ignore_ascii_case("Scripts"))
    {
        return Err("所选 Python 不是可核验的标准 Windows venv 启动器".into());
    }
    let cfg = scripts
        .parent()
        .ok_or("venv 根目录无效")?
        .join("pyvenv.cfg");
    let metadata = std::fs::symlink_metadata(&cfg).map_err(|_| "缺少 venv pyvenv.cfg")?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > 8192 {
        return Err("venv 配置文件类型或大小无效".into());
    }
    let text = std::fs::read_to_string(cfg).map_err(|_| "无法读取 venv 配置")?;
    let mut entries = std::collections::HashMap::new();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            if entries
                .insert(key.trim().to_ascii_lowercase(), value.trim())
                .is_some()
            {
                return Err("venv 配置字段重复，无法核验".into());
            }
        }
    }
    let home = Path::new(entries.get("home").ok_or("venv 配置缺少 home")?);
    if !home.is_absolute() || !same_path(&home.join("python.exe"), image) {
        return Err("venv home 与端口进程 Python 不一致".into());
    }
    for key in ["base-executable", "executable"] {
        if let Some(value) = entries.get(key) {
            let path = Path::new(value);
            if !path.is_absolute() || !same_path(path, image) {
                return Err("venv base-executable/executable 与进程不一致".into());
            }
        }
    }
    Ok(())
}

#[cfg(windows)]
fn validate_arguments(
    profile: &ServiceProfile,
    image: &Path,
    argv: &[String],
) -> Result<(), String> {
    let python = Path::new(&profile.python_path);
    if !python.is_absolute() || !python.is_file() {
        return Err("接管需要明确选择实际 Python 可执行文件的绝对路径".into());
    }
    if argv
        .first()
        .is_none_or(|value| !same_path(Path::new(value.trim_start_matches("\\??\\")), python))
    {
        return Err("进程 argv[0] 与所选 Python 不一致".into());
    }
    if !same_path(python, image) {
        validate_venv_base(python, image)?;
    }
    validate_server_arguments(profile, argv)
}

#[cfg(windows)]
fn listener_matches_requested(
    observed: &crate::network::ListenEndpoint,
    requested: &crate::network::ListenEndpoint,
) -> bool {
    observed.address == requested.address
        || (observed.listen_address.ip().is_unspecified()
            && observed.listen_address.is_ipv4() == requested.address.is_ipv4()
            && observed.port == requested.port)
}

#[cfg(windows)]
fn validate_server_arguments(profile: &ServiceProfile, argv: &[String]) -> Result<(), String> {
    let mut index = 1;
    while argv
        .get(index)
        .is_some_and(|arg| matches!(arg.as_str(), "-u" | "-B"))
    {
        index += 1;
    }
    if argv.get(index).map(String::as_str) != Some("-m")
        || argv.get(index + 1).map(String::as_str) != Some("serve.server")
    {
        return Err("端口进程并非 Python -m serve.server，拒绝接管".into());
    }
    index += 2;
    let mut options = std::collections::HashMap::new();
    while index < argv.len() {
        let name = argv[index].as_str();
        if matches!(name, "--api-monitor" | "--no-open-browser" | "--lazy") {
            index += 1;
            continue;
        }
        if !matches!(name, "--engine" | "--config" | "--host" | "--port") {
            return Err("实例包含不在可核验范围内的启动参数，拒绝接管".into());
        }
        let value = argv.get(index + 1).ok_or("Strata 启动参数缺少值")?;
        if options.insert(name, value.as_str()).is_some() {
            return Err("Strata 启动参数重复，无法确认真实配置".into());
        }
        index += 2;
    }
    if options
        .get("--engine")
        .is_some_and(|engine| *engine != "strata")
    {
        return Err("该实例并非 Strata 引擎".into());
    }
    let config = Path::new(
        options
            .get("--config")
            .ok_or("实例缺少明确的 --config 绝对路径")?,
    );
    if !config.is_absolute() || !same_path(config, Path::new(&profile.config_path)) {
        return Err(crate::diagnostics::error(
            "STARTUP_EXTERNAL_CONFIG_MISMATCH",
            "实例配置路径与所选档案不一致；已有 Strata 实例使用其他配置，请在正在运行该实例的 Manager 窗口切换模型",
            "prepare",
        ));
    }
    let config_json = crate::storage::read(profile)?;
    let port = options
        .get("--port")
        .map(|port| port.parse::<u16>())
        .transpose()
        .map_err(|_| "实例端口参数无效")?
        .or_else(|| {
            config_json
                .get("port")
                .and_then(Value::as_u64)
                .and_then(|value| u16::try_from(value).ok())
        })
        .unwrap_or(8080);
    if port != local_port(profile)? {
        return Err("实例启动端口与所选服务不一致".into());
    }
    let host = options
        .get("--host")
        .copied()
        .or_else(|| config_json.get("host").and_then(Value::as_str))
        .unwrap_or("127.0.0.1");
    let observed =
        crate::network::endpoint(&serde_json::json!({"host":host,"port":port}), profile)?;
    let requested = crate::network::endpoint(&serde_json::json!({}), profile)?;
    if !listener_matches_requested(&observed, &requested) {
        return Err("实例监听地址与所选本机服务不一致，拒绝接管".into());
    }
    Ok(())
}

/// Check listeners without treating a failed ownership query as an unused port.
pub fn port_accepting(profile: &ServiceProfile) -> Result<bool, String> {
    let port = local_port(profile)?;
    #[cfg(windows)]
    {
        platform::listening_ids(port).map(|ids| !ids.is_empty())
    }
    #[cfg(not(windows))]
    {
        let url = crate::http::endpoint(profile, "/health")?;
        let ips = match url.host() {
            Some(url::Host::Ipv4(ip)) => vec![std::net::IpAddr::V4(ip)],
            Some(url::Host::Ipv6(ip)) => vec![std::net::IpAddr::V6(ip)],
            _ => vec![
                std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                std::net::IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
            ],
        };
        let mut uncertain = None;
        for ip in ips {
            match std::net::TcpStream::connect_timeout(
                &std::net::SocketAddr::new(ip, port),
                std::time::Duration::from_millis(500),
            ) {
                Ok(_) => return Ok(true),
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => {}
                Err(error) => uncertain = Some(error),
            }
        }
        match uncertain {
            Some(error) => Err(format!("无法确认监听状态: {error}")),
            None => Ok(false),
        }
    }
}

pub fn ensure_idle(status: &Value, metrics: &Value) -> Result<(), String> {
    if status.get("service").and_then(Value::as_str) != Some("strata") {
        return Err("HTTP 服务未提供真实 Strata 身份状态".into());
    }
    if status
        .pointer("/activity/in_flight")
        .and_then(Value::as_u64)
        != Some(0)
    {
        return Err("服务有活动或排队请求，接管已拒绝".into());
    }
    let live = metrics
        .get("live")
        .ok_or("缺少服务活动状态，不能安全接管")?;
    if !matches!(
        live.get("state").and_then(Value::as_str),
        Some("idle" | "unloaded")
    ) || live.get("queued").and_then(Value::as_u64) != Some(0)
        || ["running", "waiting", "outside_slots"]
            .iter()
            .any(|key| live.get(key).is_some_and(|value| value.as_u64() != Some(0)))
    {
        return Err("服务有活动/排队/并行请求，接管已拒绝".into());
    }
    Ok(())
}

#[cfg(windows)]
mod platform {
    use super::*;
    use windows_sys::Win32::{
        Foundation::*,
        NetworkManagement::IpHelper::{
            GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, MIB_TCP_STATE_LISTEN,
            TCP_TABLE_OWNER_PID_LISTENER,
        },
        Networking::WinSock::{AF_INET, AF_INET6},
        Security::{
            GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TokenIntegrityLevel,
            TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
        },
        System::{Diagnostics::ToolHelp::*, LibraryLoader::*, Threading::*},
        UI::Shell::CommandLineToArgvW,
    };
    const STOP_PROCESS_ACCESS: u32 =
        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE;
    const JOB_PROCESS_ACCESS: u32 = STOP_PROCESS_ACCESS | PROCESS_SET_QUOTA;

    unsafe fn open_stoppable(pid: u32) -> Result<(HANDLE, bool), std::io::Error> {
        let handle = OpenProcess(JOB_PROCESS_ACCESS, 0, pid);
        if !handle.is_null() {
            return Ok((handle, true));
        }
        let quota_error = std::io::Error::last_os_error();
        if quota_error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) {
            let fallback = OpenProcess(STOP_PROCESS_ACCESS, 0, pid);
            if !fallback.is_null() {
                return Ok((fallback, false));
            }
            return Err(std::io::Error::last_os_error());
        }
        Err(quota_error)
    }

    unsafe fn integrity_rid(process: HANDLE) -> Option<u32> {
        struct TokenGuard(HANDLE);
        impl Drop for TokenGuard {
            fn drop(&mut self) {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
        let mut raw_token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut raw_token) == 0 || raw_token.is_null() {
            return None;
        }
        let token = TokenGuard(raw_token);
        let mut length = 0u32;
        GetTokenInformation(
            token.0,
            TokenIntegrityLevel,
            std::ptr::null_mut(),
            0,
            &mut length,
        );
        if length < std::mem::size_of::<TOKEN_MANDATORY_LABEL>() as u32 || length > 4096 {
            return None;
        }
        let mut words = vec![0usize; (length as usize).div_ceil(std::mem::size_of::<usize>())];
        if GetTokenInformation(
            token.0,
            TokenIntegrityLevel,
            words.as_mut_ptr().cast(),
            length,
            &mut length,
        ) == 0
        {
            return None;
        }
        let label = &*words.as_ptr().cast::<TOKEN_MANDATORY_LABEL>();
        let sid = label.Label.Sid;
        if sid.is_null() {
            return None;
        }
        let count_ptr = GetSidSubAuthorityCount(sid);
        if count_ptr.is_null() || *count_ptr == 0 {
            return None;
        }
        let rid_ptr = GetSidSubAuthority(sid, u32::from(*count_ptr - 1));
        if rid_ptr.is_null() {
            return None;
        }
        Some(*rid_ptr)
    }

    unsafe fn process_has_higher_integrity(target: HANDLE) -> bool {
        matches!(
            (integrity_rid(target), integrity_rid(GetCurrentProcess())),
            (Some(target_rid), Some(current_rid)) if target_rid > current_rid
        )
    }

    unsafe fn stop_permission_error(target: HANDLE, error: &std::io::Error) -> String {
        if error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) {
            if process_has_higher_integrity(target) {
                return format!(
                    "无法取得已核验实例停止权限（目标服务以更高权限运行，如管理员模式；请先手动停止该服务，或以管理员身份运行 Strata Manager 后重试）：{error}"
                );
            }
            return format!(
                "无法取得已核验实例停止权限（访问被拒绝；请先手动停止该服务，或以与该进程相同的用户权限运行 Strata Manager）：{error}"
            );
        }
        format!("无法取得已核验实例停止权限：{error}")
    }

    unsafe fn snapshot_process_rows() -> Result<Vec<(u32, u32)>, String> {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Err("无法完整获取实例子树，拒绝停止".into());
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of_val(&entry) as u32;
        let mut rows = vec![];
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next != 0 {
            rows.push((entry.th32ProcessID, entry.th32ParentProcessID));
            next = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
        Ok(rows)
    }

    unsafe fn terminate_verified_handle(
        handle: HANDLE,
        pid: u32,
        label: &str,
    ) -> Result<(), String> {
        if WaitForSingleObject(handle, 0) == WAIT_OBJECT_0 {
            return Ok(());
        }
        if TerminateProcess(handle, 1) == 0 {
            let error = std::io::Error::last_os_error();
            // Windows returns ERROR_ACCESS_DENIED if the target entered rundown
            // (e.g. clean exit from /unload) right before TerminateProcess ran.
            if WaitForSingleObject(handle, 200) == WAIT_OBJECT_0 {
                return Ok(());
            }
            return Err(format!("{label}（PID {pid}）：{error}"));
        }
        Ok(())
    }

    pub struct VerifiedExternal {
        pub pid: u32,
        pub created: u64,
        image: PathBuf,
        command: String,
        handle: HANDLE,
        launcher: Option<Box<VerifiedExternal>>,
    }
    unsafe impl Send for VerifiedExternal {}
    impl Drop for VerifiedExternal {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
    pub(crate) fn creation_time(handle: HANDLE) -> Result<u64, String> {
        unsafe {
            let mut created: FILETIME = std::mem::zeroed();
            let mut exit = created;
            let mut kernel = created;
            let mut user = created;
            if GetProcessTimes(handle, &mut created, &mut exit, &mut kernel, &mut user) == 0 {
                return Err("无法确认进程创建时间".into());
            }
            Ok(((created.dwHighDateTime as u64) << 32) | created.dwLowDateTime as u64)
        }
    }
    pub(crate) fn identity(handle: HANDLE) -> Result<(u64, PathBuf), String> {
        unsafe {
            let created = creation_time(handle)?;
            let mut image = vec![0u16; 32768];
            let mut length = image.len() as u32;
            if QueryFullProcessImageNameW(handle, 0, image.as_mut_ptr(), &mut length) == 0 {
                return Err("无法确认进程可执行文件".into());
            }
            Ok((
                created,
                PathBuf::from(
                    String::from_utf16(&image[..length as usize])
                        .map_err(|_| "进程路径Unicode无效")?,
                ),
            ))
        }
    }
    pub(crate) fn arguments(command: &str) -> Result<Vec<String>, String> {
        if command.is_empty() || command.encode_utf16().count() > 32767 || command.contains('\0') {
            return Err("完整启动参数为空、超长或包含无效字符".into());
        }
        let wide: Vec<_> = command.encode_utf16().chain(std::iter::once(0)).collect();
        let mut count = 0;
        unsafe {
            let pointers = CommandLineToArgvW(wide.as_ptr(), &mut count);
            if pointers.is_null() {
                return Err("无法解析完整启动参数".into());
            }
            let result = (|| {
                if !(1..=256).contains(&count) {
                    return Err("启动参数数量超出可核验范围".into());
                }
                let mut args = vec![];
                for index in 0..count as usize {
                    let pointer = *pointers.add(index);
                    let mut length = 0;
                    while *pointer.add(length) != 0 {
                        length += 1;
                    }
                    args.push(
                        String::from_utf16(std::slice::from_raw_parts(pointer, length))
                            .map_err(|_| "启动参数Unicode无效")?,
                    );
                }
                Ok(args)
            })();
            LocalFree(pointers as _);
            result
        }
    }
    #[repr(C)]
    struct NativeUnicodeString {
        length: u16,
        maximum_length: u16,
        buffer: *const u16,
    }
    fn decode_command_buffer(words: &[usize], returned: usize) -> Result<String, String> {
        let header_size = std::mem::size_of::<NativeUnicodeString>();
        if returned < header_size || returned > std::mem::size_of_val(words) {
            return Err("进程命令行响应长度无效".into());
        }
        // usize storage aligns the native pointer-bearing header. The kernel
        // returns a local pointer; validate its entire UTF-16 range before use.
        let header = unsafe { &*words.as_ptr().cast::<NativeUnicodeString>() };
        let base = words.as_ptr() as usize;
        let start = header.buffer as usize;
        let length = usize::from(header.length);
        let maximum = usize::from(header.maximum_length);
        if length == 0
            || !length.is_multiple_of(2)
            || !maximum.is_multiple_of(2)
            || maximum < length
            || !start.is_multiple_of(std::mem::align_of::<u16>())
            || start < base + header_size
            || start
                .checked_add(maximum)
                .is_none_or(|end| end > base + returned)
        {
            return Err("进程命令行Unicode范围无效".into());
        }
        let wide = unsafe { std::slice::from_raw_parts(header.buffer, length / 2) };
        if wide.contains(&0) {
            return Err("进程命令行包含嵌入的空字符".into());
        }
        String::from_utf16(wide).map_err(|_| "进程命令行Unicode无效".into())
    }
    pub(crate) fn command_for(handle: HANDLE) -> Result<String, String> {
        type Query =
            unsafe extern "system" fn(HANDLE, i32, *mut std::ffi::c_void, u32, *mut u32) -> i32;
        // ProcessCommandLineInformation is also used by sysinfo on Windows 8.1+.
        // Resolve dynamically and fail closed when unavailable. Query the held
        // handle instead of looking the PID up again or starting a WMI helper.
        unsafe {
            if WaitForSingleObject(handle, 0) != WAIT_TIMEOUT {
                return Err("进程已经退出，无法核验完整命令行".into());
            }
            let module_name: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
            let module = GetModuleHandleW(module_name.as_ptr());
            if module.is_null() {
                return Err("系统进程命令行接口不可用".into());
            }
            let address = GetProcAddress(module, c"NtQueryInformationProcess".as_ptr().cast())
                .ok_or("系统进程命令行接口不可用")?;
            let query: Query = std::mem::transmute(address);
            const CAPACITY: usize = 128 * 1024;
            let mut words = vec![0usize; CAPACITY / std::mem::size_of::<usize>()];
            let mut returned = 0;
            let status = query(
                handle,
                60,
                words.as_mut_ptr().cast(),
                CAPACITY as u32,
                &mut returned,
            );
            if status < 0 {
                return Err(format!(
                    "无法读取完整进程命令行（系统状态 0x{:08X}）",
                    status as u32
                ));
            }
            let command = decode_command_buffer(&words, returned as usize)?;
            if WaitForSingleObject(handle, 0) != WAIT_TIMEOUT {
                return Err("进程在核验命令行时退出".into());
            }
            Ok(command)
        }
    }
    fn parent_pid(pid: u32) -> Result<u32, String> {
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return Err("无法核验 venv 父进程".into());
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of_val(&entry) as u32;
            let mut next = Process32FirstW(snapshot, &mut entry);
            let mut parent = None;
            while next != 0 {
                if entry.th32ProcessID == pid {
                    parent = Some(entry.th32ParentProcessID);
                    break;
                }
                next = Process32NextW(snapshot, &mut entry);
            }
            CloseHandle(snapshot);
            parent.ok_or_else(|| "venv 子进程已退出".into())
        }
    }
    fn inspect(pid: u32) -> Result<VerifiedExternal, String> {
        let handle = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                0,
                pid,
            )
        };
        if handle.is_null() {
            return Err("无法打开端口/venv进程核验身份".into());
        }
        let result = (|| {
            let (created, image) = identity(handle)?;
            Ok(VerifiedExternal {
                pid,
                created,
                image,
                command: command_for(handle)?,
                handle,
                launcher: None,
            })
        })();
        if result.is_err() {
            unsafe {
                CloseHandle(handle);
            }
        }
        result
    }
    fn validate_chain(
        profile: &ServiceProfile,
        instance: &VerifiedExternal,
        launcher: Option<&VerifiedExternal>,
    ) -> Result<(), String> {
        let argv = arguments(&instance.command)?;
        if let Some(parent) = launcher {
            let parent_argv = arguments(&parent.command)?;
            if parent_pid(instance.pid)? != parent.pid
                || parent.created >= instance.created
                || !same_path(Path::new(&profile.python_path), &parent.image)
                || argv.first().is_none_or(|value| {
                    let executable = Path::new(value.trim_start_matches("\\??\\"));
                    !same_path(executable, &instance.image)
                        && !same_path(executable, Path::new(&profile.python_path))
                })
                || argv.get(1..) != parent_argv.get(1..)
            {
                return Err("venv 父子身份、创建顺序或完整启动参数不匹配".into());
            }
            validate_arguments(profile, &parent.image, &parent_argv)?;
            validate_venv_base(Path::new(&profile.python_path), &instance.image)?;
            validate_server_arguments(profile, &argv)
        } else {
            // A Windows venv can retain its redirector path in argv[0] while
            // the child image is the base Python. Either argv spelling still
            // requires the exact live launcher and its complete arguments.
            if !same_path(Path::new(&profile.python_path), &instance.image) {
                return Err("venv 基础解释器需要核验存活的启动器父进程".into());
            }
            validate_arguments(profile, &instance.image, &argv)
        }
    }
    fn parse_listener_table(
        words: &[u32],
        length: usize,
        family: u32,
        port: u16,
    ) -> Result<Vec<u32>, String> {
        let row_size = match family {
            value if value == AF_INET as u32 => std::mem::size_of::<MIB_TCPROW_OWNER_PID>(),
            value if value == AF_INET6 as u32 => std::mem::size_of::<MIB_TCP6ROW_OWNER_PID>(),
            _ => return Err("监听端口查询地址族无效".into()),
        };
        let header_size = std::mem::size_of::<u32>();
        if length < header_size || length > std::mem::size_of_val(words) {
            return Err("监听端口表长度无效".into());
        }
        let count = words[0] as usize;
        let required = count
            .checked_mul(row_size)
            .and_then(|rows| rows.checked_add(header_size))
            .ok_or("监听端口表大小溢出")?;
        if required > length {
            return Err("监听端口表记录被截断".into());
        }
        let mut ids = Vec::new();
        for index in 0..count {
            // The checked byte range covers each SDK row. Avoid relying on struct
            // alignment when reading the trailing variable-length table array.
            let pointer = unsafe {
                words
                    .as_ptr()
                    .cast::<u8>()
                    .add(header_size + index * row_size)
            };
            let (state, network_port, pid) = unsafe {
                if family == AF_INET as u32 {
                    let row = pointer.cast::<MIB_TCPROW_OWNER_PID>().read_unaligned();
                    (row.dwState, row.dwLocalPort, row.dwOwningPid)
                } else {
                    let row = pointer.cast::<MIB_TCP6ROW_OWNER_PID>().read_unaligned();
                    (row.dwState, row.dwLocalPort, row.dwOwningPid)
                }
            };
            // Windows stores the port in network byte order in the low 16 bits.
            if state == MIB_TCP_STATE_LISTEN as u32 && u16::from_be(network_port as u16) == port {
                if pid == 0 {
                    return Err("监听端口进程 PID 无效，无法确认归属".into());
                }
                ids.push(pid);
            }
        }
        Ok(ids)
    }
    fn listener_ids_for_family(port: u16, family: u32) -> Result<Vec<u32>, String> {
        let mut length = 0u32;
        let status = unsafe {
            GetExtendedTcpTable(
                std::ptr::null_mut(),
                &mut length,
                0,
                family,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            )
        };
        if status != ERROR_INSUFFICIENT_BUFFER && status != NO_ERROR {
            return Err(format!(
                "无法读取监听端口表（地址族 {family}，系统错误 {status}）"
            ));
        }
        // A changing connection table can require a larger buffer between calls.
        // Bound both allocation and retries; failure is never an empty result.
        for _ in 0..4 {
            if !(4..=4 * 1024 * 1024).contains(&length) {
                return Err("监听端口表大小无效".into());
            }
            // The native API writes DWORD-based records, so allocate DWORD-aligned
            // storage rather than assuming that a Vec<u8> has sufficient alignment.
            let mut words = vec![0u32; (length as usize).div_ceil(4)];
            let status = unsafe {
                GetExtendedTcpTable(
                    words.as_mut_ptr().cast(),
                    &mut length,
                    0,
                    family,
                    TCP_TABLE_OWNER_PID_LISTENER,
                    0,
                )
            };
            if status == ERROR_INSUFFICIENT_BUFFER {
                continue;
            }
            if status != NO_ERROR {
                return Err(format!(
                    "无法读取监听端口表（地址族 {family}，系统错误 {status}）"
                ));
            }
            return parse_listener_table(&words, length as usize, family, port);
        }
        Err("监听端口表持续变化，无法确认归属".into())
    }
    pub(super) fn listening_ids(port: u16) -> Result<Vec<u32>, String> {
        let mut ids = listener_ids_for_family(port, AF_INET as u32)?;
        ids.extend(listener_ids_for_family(port, AF_INET6 as u32)?);
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }
    pub fn detect(profile: &ServiceProfile) -> Result<Option<VerifiedExternal>, String> {
        let ids = listening_ids(local_port(profile)?)?;
        if ids.is_empty() {
            return Ok(None);
        }
        if ids.len() != 1 {
            return Err("端口存在多个监听进程，无法安全确定实例".into());
        }
        let mut candidate = inspect(ids[0])?;
        if validate_chain(profile, &candidate, None).is_err() {
            let launcher = inspect(parent_pid(candidate.pid)?)?;
            validate_chain(profile, &candidate, Some(&launcher))?;
            candidate.launcher = Some(Box::new(launcher));
        }
        candidate.revalidate(profile)?;
        Ok(Some(candidate))
    }
    impl VerifiedExternal {
        /// A listener may be the child of the standard Windows venv launcher.
        /// Only a launcher whose full identity was verified by `detect` counts.
        pub fn belongs_to_owned_process(&self, owned_pid: u32) -> bool {
            self.pid == owned_pid
                || self
                    .launcher
                    .as_ref()
                    .is_some_and(|launcher| launcher.pid == owned_pid)
        }
        pub fn revalidate(&self, profile: &ServiceProfile) -> Result<(), String> {
            self.revalidate_with_launcher(profile, self.launcher.as_deref())?;
            if listening_ids(local_port(profile)?)? != vec![self.pid] {
                return Err("监听端口已不属于原已核验实例，未卸载或停止任何进程".into());
            }
            Ok(())
        }
        fn revalidate_with_launcher(
            &self,
            profile: &ServiceProfile,
            launcher: Option<&VerifiedExternal>,
        ) -> Result<(), String> {
            if unsafe { WaitForSingleObject(self.handle, 0) } != WAIT_TIMEOUT {
                return Err("已核验实例已经退出，拒绝接管".into());
            }
            let (created, image) = identity(self.handle)?;
            let command = command_for(self.handle)?;
            if created != self.created || image != self.image || command != self.command {
                return Err("PID创建时间或进程身份已变化，拒绝接管".into());
            }
            if let Some(parent) = launcher {
                parent.revalidate_with_launcher(profile, None)?;
            }
            validate_chain(profile, self, launcher)
        }
        pub fn stop_verified_tree(
            &self,
            profile: &ServiceProfile,
            before_stop: impl FnOnce() -> Result<(), String>,
        ) -> Result<(), String> {
            self.revalidate(profile)?;
            unsafe {
                use windows_sys::Win32::System::JobObjects::*;
                struct NoKillJob(HANDLE);
                impl Drop for NoKillJob {
                    fn drop(&mut self) {
                        unsafe {
                            CloseHandle(self.0);
                        }
                    }
                }
                struct CapturedProcess {
                    process: VerifiedExternal,
                    in_job: bool,
                }
                let (root_handle, root_can_assign_job) = open_stoppable(self.pid)
                    .map_err(|error| stop_permission_error(self.handle, &error))?;
                let (created, image) = match identity(root_handle) {
                    Ok(value) => value,
                    Err(error) => {
                        CloseHandle(root_handle);
                        return Err(error);
                    }
                };
                let root = VerifiedExternal {
                    pid: self.pid,
                    created,
                    image,
                    command: self.command.clone(),
                    handle: root_handle,
                    launcher: None,
                };
                if root.created != self.created || root.image != self.image {
                    return Err("实例PID身份已变化，未停止任何进程".into());
                }
                root.revalidate_with_launcher(profile, self.launcher.as_deref())?;
                let mut jobs = Vec::new();
                let root_in_job = if root_can_assign_job {
                    // No KILL_ON_JOB_CLOSE: any failed verification leaves the external instance alive.
                    let root_job = NoKillJob(CreateJobObjectW(std::ptr::null(), std::ptr::null()));
                    if root_job.0.is_null() {
                        return Err("无法建立接管子树核验Job，未停止实例".into());
                    }
                    if AssignProcessToJobObject(root_job.0, root.handle) == 0 {
                        return Err(format!(
                            "现有实例的 Job 不允许安全接管，未停止任何进程：{}",
                            std::io::Error::last_os_error()
                        ));
                    }
                    jobs.push(root_job);
                    true
                } else {
                    false
                };
                let mut tree: Vec<CapturedProcess> = vec![];
                let mut parents = std::collections::HashMap::from([(self.pid, self.created)]);
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                loop {
                    if std::time::Instant::now() > deadline {
                        return Err("子树仍在变化，接管已拒绝，未停止实例".into());
                    }
                    let rows = snapshot_process_rows()?;
                    let mut added = false;
                    for &(pid, parent) in &rows {
                        if parents.contains_key(&pid) {
                            continue;
                        }
                        let Some(&parent_created) = parents.get(&parent) else {
                            continue;
                        };
                        let (handle, can_assign_job) = match open_stoppable(pid) {
                            Ok(value) => value,
                            Err(error)
                                if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) =>
                            {
                                continue;
                            }
                            Err(error) => {
                                return Err(format!(
                                    "实例子进程身份/权限不可确认，未停止任何进程（PID {pid}，父 PID {parent}，根 PID {}）：{error}",
                                    self.pid,
                                ));
                            }
                        };
                        let (created, image) = match identity(handle) {
                            Ok(value) => value,
                            Err(error) => {
                                // Windows closes image paths during process rundown; skip already-exited children.
                                if WaitForSingleObject(handle, 200) == WAIT_OBJECT_0 {
                                    if let Ok(created) = creation_time(handle) {
                                        if created >= parent_created {
                                            parents.insert(pid, created);
                                        }
                                    }
                                    CloseHandle(handle);
                                    continue;
                                }
                                CloseHandle(handle);
                                return Err(error);
                            }
                        };
                        let child = VerifiedExternal {
                            pid,
                            created,
                            image,
                            command: String::new(),
                            handle,
                            launcher: None,
                        };
                        if created < parent_created {
                            return Err("检测到父PID复用，子树关联不可靠；未停止任何进程".into());
                        }
                        let mut captured = false;
                        for job in &jobs {
                            let mut in_job = 0;
                            if IsProcessInJob(child.handle, job.0, &mut in_job) == 0 {
                                return Err(format!(
                                    "无法核验子进程 {pid} 的 Job 归属，未停止实例：{}",
                                    std::io::Error::last_os_error()
                                ));
                            }
                            if in_job != 0 {
                                captured = true;
                                break;
                            }
                        }
                        if !captured && can_assign_job {
                            // An engine may already be in its own Job, created
                            // before the server entered our capture Job. Windows
                            // cannot merge those disjoint non-empty hierarchies.
                            // A fresh empty Job captures this exact verified
                            // branch as a nested subset, including future children
                            // while leaving unrelated peers of its old Job alive.
                            let branch_job =
                                NoKillJob(CreateJobObjectW(std::ptr::null(), std::ptr::null()));
                            if branch_job.0.is_null() {
                                return Err(format!(
                                    "无法建立子进程 {pid} 的接管 Job，未停止实例：{}",
                                    std::io::Error::last_os_error()
                                ));
                            }
                            if AssignProcessToJobObject(branch_job.0, child.handle) == 0 {
                                return Err(format!(
                                    "子进程 {pid} 的既有 Job 无法安全纳管，未停止实例：{}",
                                    std::io::Error::last_os_error()
                                ));
                            }
                            let mut member = 0;
                            if IsProcessInJob(child.handle, branch_job.0, &mut member) == 0
                                || member == 0
                            {
                                return Err(format!(
                                    "子进程 {pid} 未进入已核验的接管 Job，未停止实例：{}",
                                    std::io::Error::last_os_error()
                                ));
                            }
                            jobs.push(branch_job);
                            captured = true;
                        }
                        parents.insert(pid, created);
                        tree.push(CapturedProcess {
                            process: child,
                            in_job: captured,
                        });
                        added = true;
                        if tree.len() > 128 {
                            return Err("实例子树过大，拒绝接管".into());
                        }
                    }
                    if !added {
                        break;
                    }
                }
                root.revalidate_with_launcher(profile, self.launcher.as_deref())?;
                for entry in &tree {
                    if WaitForSingleObject(entry.process.handle, 0) == WAIT_OBJECT_0 {
                        continue;
                    }
                    match identity(entry.process.handle) {
                        Ok(current)
                            if current == (entry.process.created, entry.process.image.clone()) => {}
                        Ok(_) => return Err("子树进程身份已变化，未停止任何进程".into()),
                        Err(_)
                            if WaitForSingleObject(entry.process.handle, 200) == WAIT_OBJECT_0 => {}
                        Err(error) => return Err(error),
                    }
                }
                self.revalidate(profile)?;
                before_stop()?;
                self.revalidate(profile)?;
                if identity(root.handle)? != (self.created, self.image.clone()) {
                    return Err("实例身份已变化，未停止实例".into());
                }
                let has_uncontained = !root_in_job || tree.iter().any(|entry| !entry.in_job);
                for job in jobs.iter().rev() {
                    if TerminateJobObject(job.0, 1) == 0 {
                        return Err(format!(
                            "已核验实例支树停止失败，未启动新的服务：{}",
                            std::io::Error::last_os_error()
                        ));
                    }
                }
                if !root_in_job {
                    terminate_verified_handle(
                        root.handle,
                        self.pid,
                        "已核验实例停止失败，未启动新的服务",
                    )?;
                    if WaitForSingleObject(root.handle, 5000) != WAIT_OBJECT_0 {
                        return Err("已核验进程仍未退出；未启动新的服务".into());
                    }
                }
                for entry in tree.iter().rev() {
                    if !entry.in_job {
                        terminate_verified_handle(
                            entry.process.handle,
                            entry.process.pid,
                            "已核验子进程停止失败，未启动新的服务",
                        )?;
                    }
                }
                for process in tree
                    .iter()
                    .map(|entry| &entry.process)
                    .chain(std::iter::once(&root))
                {
                    if WaitForSingleObject(process.handle, 5000) != WAIT_OBJECT_0 {
                        return Err("已核验进程仍未退出；未启动新的服务".into());
                    }
                }
                if has_uncontained {
                    let sweep_deadline =
                        std::time::Instant::now() + std::time::Duration::from_secs(5);
                    loop {
                        if std::time::Instant::now() > sweep_deadline {
                            return Err("已核验派生子进程仍在产生，未启动新的服务".into());
                        }
                        let rows = snapshot_process_rows()?;
                        let mut found = false;
                        for &(pid, parent) in &rows {
                            if parents.contains_key(&pid) {
                                continue;
                            }
                            let Some(&parent_created) = parents.get(&parent) else {
                                continue;
                            };
                            let (handle, _) = match open_stoppable(pid) {
                                Ok(value) => value,
                                Err(error)
                                    if error.raw_os_error()
                                        == Some(ERROR_INVALID_PARAMETER as i32) =>
                                {
                                    continue;
                                }
                                Err(error) => {
                                    return Err(format!(
                                        "已核验派生子进程权限不可确认，未启动新的服务（PID {pid}，父 PID {parent}）：{error}"
                                    ));
                                }
                            };
                            let created = match creation_time(handle) {
                                Ok(value) => value,
                                Err(error) => {
                                    CloseHandle(handle);
                                    return Err(error);
                                }
                            };
                            let child = VerifiedExternal {
                                pid,
                                created,
                                image: PathBuf::new(),
                                command: String::new(),
                                handle,
                                launcher: None,
                            };
                            if child.created < parent_created {
                                continue;
                            }
                            terminate_verified_handle(
                                child.handle,
                                pid,
                                "已核验派生子进程停止失败，未启动新的服务",
                            )?;
                            if WaitForSingleObject(child.handle, 5000) != WAIT_OBJECT_0 {
                                return Err("已核验派生子进程仍未退出；未启动新的服务".into());
                            }
                            parents.insert(pid, child.created);
                            tree.push(CapturedProcess {
                                process: child,
                                in_job: false,
                            });
                            found = true;
                            if tree.len() > 128 {
                                return Err("实例子树过大，拒绝接管".into());
                            }
                        }
                        if !found {
                            break;
                        }
                    }
                }
                Ok(())
            }
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use std::process::{Child, Command};
        struct Fixture(Child);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        fn wait_for(path: &Path) {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while !path.is_file() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "external fixture never became ready"
                );
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
        }
        fn fixture_python() -> String {
            if let Some(selected) = std::env::var_os("STRATA_MANAGER_TEST_PYTHON") {
                return selected.to_string_lossy().into_owned();
            }
            crate::output(
                "py",
                &["-I", "-S", "-c", "import sys;print(sys.executable)"],
            )
            .expect("Python launcher is required for the isolated fixture")
        }
        struct WithoutDebugPrivilege;
        impl WithoutDebugPrivilege {
            fn enter() -> Self {
                use windows_sys::Win32::Security::{
                    AdjustTokenPrivileges, ImpersonateSelf, LookupPrivilegeValueW, RevertToSelf,
                    SecurityImpersonation, LUID_AND_ATTRIBUTES, SE_DEBUG_NAME,
                    SE_PRIVILEGE_REMOVED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
                };
                unsafe {
                    assert_ne!(
                        ImpersonateSelf(SecurityImpersonation),
                        0,
                        "ImpersonateSelf failed: {}",
                        std::io::Error::last_os_error()
                    );
                    let mut token: HANDLE = std::ptr::null_mut();
                    if OpenThreadToken(
                        GetCurrentThread(),
                        TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                        1,
                        &mut token,
                    ) == 0
                        || token.is_null()
                    {
                        let error = std::io::Error::last_os_error();
                        RevertToSelf();
                        panic!("OpenThreadToken failed: {error}");
                    }
                    let mut luid = std::mem::zeroed();
                    if LookupPrivilegeValueW(std::ptr::null(), SE_DEBUG_NAME, &mut luid) == 0 {
                        let error = std::io::Error::last_os_error();
                        CloseHandle(token);
                        RevertToSelf();
                        panic!("LookupPrivilegeValueW(SeDebugPrivilege) failed: {error}");
                    }
                    let privileges = TOKEN_PRIVILEGES {
                        PrivilegeCount: 1,
                        Privileges: [LUID_AND_ATTRIBUTES {
                            Luid: luid,
                            Attributes: SE_PRIVILEGE_REMOVED,
                        }],
                    };
                    let ok = AdjustTokenPrivileges(
                        token,
                        0,
                        &privileges,
                        0,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    );
                    let error = std::io::Error::last_os_error();
                    CloseHandle(token);
                    if ok == 0 {
                        RevertToSelf();
                        panic!("AdjustTokenPrivileges failed: {error}");
                    }
                }
                Self
            }
        }
        impl Drop for WithoutDebugPrivilege {
            fn drop(&mut self) {
                unsafe {
                    windows_sys::Win32::Security::RevertToSelf();
                }
            }
        }
        #[test]
        fn command_query_uses_a_live_handle_and_preserves_unicode_arguments() {
            let handle = unsafe {
                OpenProcess(
                    PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                    0,
                    std::process::id(),
                )
            };
            assert!(!handle.is_null());
            let result = command_for(handle);
            unsafe {
                CloseHandle(handle);
            }
            let command = result.unwrap();
            let actual = arguments(&command).unwrap();
            assert_eq!(actual, std::env::args().collect::<Vec<_>>());
            assert!(command_for(std::ptr::null_mut()).is_err());
            assert!(arguments("").is_err());
            assert!(arguments("python\0 -m serve.server").is_err());
            assert!(arguments(&"x".repeat(32768)).is_err());
            assert!(arguments(&format!("python {}", "x ".repeat(256))).is_err());
        }
        #[test]
        fn command_buffer_rejects_truncation_foreign_pointers_and_invalid_unicode() {
            let header_size = std::mem::size_of::<NativeUnicodeString>();
            let mut words = vec![0usize; 64];
            let text = "python \"D:\\模型 配置.json\""
                .encode_utf16()
                .collect::<Vec<_>>();
            let text_pointer = unsafe {
                words
                    .as_mut_ptr()
                    .cast::<u8>()
                    .add(header_size)
                    .cast::<u16>()
            };
            unsafe {
                std::ptr::copy_nonoverlapping(text.as_ptr(), text_pointer, text.len());
                std::ptr::write(
                    words.as_mut_ptr().cast::<NativeUnicodeString>(),
                    NativeUnicodeString {
                        length: (text.len() * 2) as u16,
                        maximum_length: (text.len() * 2 + 2) as u16,
                        buffer: text_pointer,
                    },
                );
            }
            let returned = header_size + text.len() * 2 + 2;
            assert_eq!(
                decode_command_buffer(&words, returned).unwrap(),
                "python \"D:\\模型 配置.json\""
            );
            for truncated in [
                0,
                header_size - 1,
                returned - 1,
                std::mem::size_of_val(words.as_slice()) + 1,
            ] {
                assert!(decode_command_buffer(&words, truncated).is_err());
            }
            let header = unsafe { &mut *words.as_mut_ptr().cast::<NativeUnicodeString>() };
            header.buffer = std::ptr::dangling::<u16>();
            assert!(decode_command_buffer(&words, returned).is_err());
            unsafe {
                (*words.as_mut_ptr().cast::<NativeUnicodeString>()).buffer = text_pointer;
            }
            unsafe {
                *text_pointer = 0xD800;
            }
            assert!(decode_command_buffer(&words, returned).is_err());
            unsafe {
                *text_pointer = 0;
            }
            assert!(decode_command_buffer(&words, returned).is_err());
        }
        #[test]
        fn native_listener_table_parser_checks_bounds_family_port_order_and_pid() {
            let port = 0x1234u16;
            let mut ipv4 = vec![
                1,
                MIB_TCP_STATE_LISTEN as u32,
                0,
                port.to_be() as u32,
                0,
                0,
                42,
            ];
            let length = std::mem::size_of_val(ipv4.as_slice());
            assert_eq!(
                parse_listener_table(&ipv4, length, AF_INET as u32, port).unwrap(),
                vec![42]
            );
            assert!(
                parse_listener_table(&ipv4, length, AF_INET as u32, port + 1)
                    .unwrap()
                    .is_empty()
            );
            for invalid_length in [0, 3, length - 1, length + 1] {
                assert!(parse_listener_table(&ipv4, invalid_length, AF_INET as u32, port).is_err());
            }
            assert!(parse_listener_table(&ipv4, length, 999, port).is_err());
            assert!(
                listener_ids_for_family(port, 999).is_err(),
                "native API failures must not be converted to an empty listener list"
            );
            ipv4[0] = u32::MAX;
            assert!(parse_listener_table(&ipv4, length, AF_INET as u32, port).is_err());
            ipv4[0] = 1;
            ipv4[6] = 0;
            assert!(parse_listener_table(&ipv4, length, AF_INET as u32, port).is_err());
            let mut ipv6 = vec![0; 15];
            ipv6[0] = 1;
            ipv6[6] = port.to_be() as u32;
            ipv6[13] = MIB_TCP_STATE_LISTEN as u32;
            ipv6[14] = 43;
            let length = std::mem::size_of_val(ipv6.as_slice());
            assert_eq!(
                parse_listener_table(&ipv6, length, AF_INET6 as u32, port).unwrap(),
                vec![43]
            );
            assert!(parse_listener_table(&ipv6, length - 1, AF_INET6 as u32, port).is_err());
        }
        #[test]
        fn native_listener_tables_track_ipv4_ipv6_owners_and_closed_sockets() {
            let ipv4 = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
            let port = ipv4.local_addr().unwrap().port();
            let ipv6 = std::net::TcpListener::bind((std::net::Ipv6Addr::LOCALHOST, port)).unwrap();
            let pid = std::process::id();
            assert_eq!(
                listener_ids_for_family(port, AF_INET as u32).unwrap(),
                vec![pid]
            );
            assert_eq!(
                listener_ids_for_family(port, AF_INET6 as u32).unwrap(),
                vec![pid]
            );
            assert_eq!(
                listening_ids(port).unwrap(),
                vec![pid],
                "one PID across two address families must be deduplicated"
            );
            for listener in [&ipv4, &ipv6] {
                let client = std::net::TcpStream::connect_timeout(
                    &listener.local_addr().unwrap(),
                    std::time::Duration::from_secs(1),
                )
                .unwrap();
                let accepted = listener.accept().unwrap();
                drop(client);
                drop(accepted);
            }
            let profile = ServiceProfile {
                id: "native-listener-fixture".into(),
                name: "".into(),
                base_url: format!("http://127.0.0.1:{port}"),
                install_dir: "".into(),
                config_path: "".into(),
                python_path: std::env::current_exe().unwrap().to_string_lossy().into(),
                managed: false,
            };
            assert!(port_accepting(&profile).unwrap());
            assert!(
                detect(&profile).is_err(),
                "a Rust listener must never be identified as Strata"
            );
            assert_eq!(listening_ids(port).unwrap(), vec![pid]);
            drop(ipv4);
            drop(ipv6);
            assert!(listening_ids(port).unwrap().is_empty());
            assert!(!port_accepting(&profile).unwrap());
            assert!(detect(&profile).unwrap().is_none());
        }
        #[test]
        fn existing_engine_job_is_captured_as_its_exact_branch_without_killing_unrelated_peers() {
            use windows_sys::Win32::System::JobObjects::*;
            struct EngineJob(HANDLE);
            impl Drop for EngineJob {
                fn drop(&mut self) {
                    unsafe {
                        TerminateJobObject(self.0, 1);
                        CloseHandle(self.0);
                    }
                }
            }
            struct ProcessHandle(HANDLE);
            impl Drop for ProcessHandle {
                fn drop(&mut self) {
                    unsafe {
                        CloseHandle(self.0);
                    }
                }
            }
            let python = crate::output(
                "py",
                &["-I", "-S", "-c", "import sys;print(sys.executable)"],
            )
            .unwrap();
            let temp = tempfile::tempdir().unwrap();
            let name = format!("Local\\StrataFixtureEngine-{}", uuid::Uuid::new_v4());
            let wide: Vec<_> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let engine_job =
                EngineJob(unsafe { CreateJobObjectW(std::ptr::null(), wide.as_ptr()) });
            assert!(!engine_job.0.is_null());
            std::fs::create_dir(temp.path().join("serve")).unwrap();
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            drop(listener);
            let config = temp.path().join("strata.json");
            std::fs::write(
                &config,
                serde_json::to_vec(&serde_json::json!({"port":port,"host":"127.0.0.1"})).unwrap(),
            )
            .unwrap();
            std::fs::write(temp.path().join("serve/server.py"),r#"import ctypes,json,os,pathlib,socket,subprocess,sys,time
k=ctypes.WinDLL('kernel32',use_last_error=True)
k.OpenJobObjectW.argtypes=[ctypes.c_uint32,ctypes.c_int,ctypes.c_wchar_p];k.OpenJobObjectW.restype=ctypes.c_void_p
k.AssignProcessToJobObject.argtypes=[ctypes.c_void_p,ctypes.c_void_p];k.AssignProcessToJobObject.restype=ctypes.c_int
job=k.OpenJobObjectW(1,False,os.environ['FIXTURE_ENGINE_JOB'])
assert job,ctypes.get_last_error()
engine_code='''import json,os,pathlib,subprocess,sys,time
while not pathlib.Path('allow-engine').exists():time.sleep(0.01)
grandchild=subprocess.Popen([sys.executable,'-c','import time;time.sleep(90)'],creationflags=0x08000000)
pathlib.Path('engine-tree.json').write_text(json.dumps({'engine':os.getpid(),'grandchild':grandchild.pid}))
time.sleep(90)
'''
engine=subprocess.Popen([sys.executable,'-c',engine_code],creationflags=0x08000000)
assert k.AssignProcessToJobObject(job,int(engine._handle)),ctypes.get_last_error()
pathlib.Path('allow-engine').write_text('ready')
while not pathlib.Path('engine-tree.json').exists():time.sleep(0.01)
s=socket.socket();s.bind(('127.0.0.1',int(sys.argv[sys.argv.index('--port')+1])));s.listen()
pathlib.Path('ready').write_text('ready')
time.sleep(90)
"#).unwrap();
            let profile = ServiceProfile {
                id: "nested-job-fixture".into(),
                name: String::new(),
                base_url: format!("http://127.0.0.1:{port}"),
                install_dir: temp.path().to_string_lossy().into(),
                python_path: python.clone(),
                config_path: config.to_string_lossy().into(),
                managed: true,
            };
            let mut command = Command::new(&python);
            command
                .current_dir(temp.path())
                .args(["-u", "-m", "serve.server", "--engine", "strata", "--config"])
                .arg(&config)
                .args(["--host", "127.0.0.1", "--port", &port.to_string()])
                .env("FIXTURE_ENGINE_JOB", &name);
            crate::processes::hidden(&mut command);
            let mut server = Fixture(command.spawn().unwrap());
            wait_for(&temp.path().join("ready"));
            let tree: Value = serde_json::from_slice(
                &std::fs::read(temp.path().join("engine-tree.json")).unwrap(),
            )
            .unwrap();
            let open = |pid: u32| {
                let handle = unsafe {
                    OpenProcess(
                        PROCESS_QUERY_LIMITED_INFORMATION
                            | PROCESS_SYNCHRONIZE
                            | PROCESS_TERMINATE
                            | PROCESS_SET_QUOTA,
                        0,
                        pid,
                    )
                };
                assert!(!handle.is_null());
                ProcessHandle(handle)
            };
            let engine = open(tree["engine"].as_u64().unwrap() as u32);
            let grandchild = open(tree["grandchild"].as_u64().unwrap() as u32);
            let mut peer_command = Command::new(&python);
            peer_command.args(["-c", "import time;time.sleep(90)"]);
            crate::processes::hidden(&mut peer_command);
            let mut unrelated = Fixture(peer_command.spawn().unwrap());
            let peer = open(unrelated.0.id());
            assert_ne!(unsafe { AssignProcessToJobObject(engine_job.0, peer.0) }, 0);
            let candidate = detect(&profile).unwrap().unwrap();
            // Reproduce the previous failure with a non-empty disjoint Job.
            let rejected_job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            let root = open(candidate.pid);
            assert_ne!(unsafe { AssignProcessToJobObject(rejected_job, root.0) }, 0);
            assert_eq!(
                unsafe { AssignProcessToJobObject(rejected_job, engine.0) },
                0
            );
            assert_eq!(unsafe { GetLastError() }, ERROR_ACCESS_DENIED);
            unsafe {
                CloseHandle(rejected_job);
            }
            assert!(candidate
                .stop_verified_tree(&profile, || Err("fixture idle/auth guard refusal".into()))
                .is_err());
            for process in [&root, &engine, &grandchild, &peer] {
                assert_eq!(unsafe { WaitForSingleObject(process.0, 0) }, WAIT_TIMEOUT);
            }
            candidate.revalidate(&profile).unwrap();
            candidate.stop_verified_tree(&profile, || Ok(())).unwrap();
            for process in [&root, &engine, &grandchild] {
                assert_eq!(
                    unsafe { WaitForSingleObject(process.0, 5000) },
                    WAIT_OBJECT_0
                );
            }
            assert_eq!(unsafe { WaitForSingleObject(peer.0, 0) }, WAIT_TIMEOUT);
            assert!(server.0.try_wait().unwrap().is_some());
            assert!(unrelated.0.try_wait().unwrap().is_none());
        }
        #[test]
        fn external_configuration_mismatch_keeps_strict_identity_and_reports_prepare_conflict() {
            let temp = tempfile::tempdir().unwrap();
            let image = std::env::current_exe().unwrap();
            let selected = temp.path().join("selected.json");
            let running = temp.path().join("running.json");
            for config in [&selected, &running] {
                std::fs::write(config, b"{\"port\":18339}").unwrap();
            }
            let profile = ServiceProfile {
                id: "configuration-mismatch-fixture".into(),
                name: "".into(),
                base_url: "http://127.0.0.1:18339".into(),
                install_dir: temp.path().to_string_lossy().into(),
                config_path: selected.to_string_lossy().into(),
                python_path: image.to_string_lossy().into(),
                managed: true,
            };
            let mut argv = vec![
                image.to_string_lossy().into_owned(),
                "-m".into(),
                "serve.server".into(),
                "--config".into(),
                selected.to_string_lossy().into_owned(),
                "--port".into(),
                "18339".into(),
            ];
            assert!(validate_arguments(&profile, &image, &argv).is_ok());
            argv[4] = running.to_string_lossy().into_owned();
            let raw = validate_arguments(&profile, &image, &argv).unwrap_err();
            let error: Value = serde_json::from_str(&raw)
                .expect("configuration conflict must be a structured startup diagnostic");
            assert_eq!(error["code"], "STARTUP_EXTERNAL_CONFIG_MISMATCH");
            assert_eq!(error["details"]["startupPhase"], "prepare");
            let message = error["message"].as_str().unwrap();
            assert!(message.contains("其他配置"), "{message}");
            assert!(message.contains("Manager 窗口"), "{message}");
        }
        #[test]
        fn full_python_arguments_reject_wrong_config_port_module_and_extra_flags() {
            let temp = tempfile::tempdir().unwrap();
            let image = std::env::current_exe().unwrap();
            let config = temp.path().join("strata.json");
            std::fs::write(&config, b"{\"port\":18339}").unwrap();
            let profile = ServiceProfile {
                id: "fixture".into(),
                name: "".into(),
                base_url: "http://127.0.0.1:18339".into(),
                install_dir: temp.path().to_string_lossy().into(),
                config_path: config.to_string_lossy().into(),
                python_path: image.to_string_lossy().into(),
                managed: true,
            };
            let argv = vec![
                image.to_string_lossy().into_owned(),
                "-u".into(),
                "-m".into(),
                "serve.server".into(),
                "--engine".into(),
                "strata".into(),
                "--config".into(),
                config.to_string_lossy().into_owned(),
                "--host".into(),
                "127.0.0.1".into(),
                "--port".into(),
                "18339".into(),
            ];
            assert!(validate_arguments(&profile, &image, &argv).is_ok());
            let mut lazy = argv.clone();
            lazy.push("--lazy".into());
            assert!(validate_arguments(&profile, &image, &lazy).is_ok());
            lazy.push("true".into());
            assert!(validate_arguments(&profile, &image, &lazy).is_err());
            let parsed=arguments(&format!("\"{}\" -u -m serve.server --engine strata --config \"{}\" --host 127.0.0.1 --port 18339",image.display(),config.display())).unwrap();
            assert_eq!(parsed, argv);
            for (index, value) in [
                (3, "not_strata.server"),
                (7, "relative.json"),
                (9, "192.0.2.1"),
                (11, "18340"),
            ] {
                let mut wrong = argv.clone();
                wrong[index] = value.into();
                assert!(validate_arguments(&profile, &image, &wrong).is_err());
            }
            let mut extra = argv.clone();
            extra.extend(["--port".into(), "18339".into()]);
            assert!(validate_arguments(&profile, &image, &extra).is_err());
            let mut extra = argv;
            extra.extend(["--api-key".into(), "never-print-this".into()]);
            assert!(validate_arguments(&profile, &image, &extra).is_err());
            let mut remote = profile;
            remote.base_url = "http://example.com:18339".into();
            assert!(local_port(&remote).is_err());
        }
        #[test]
        fn wildcard_listener_matches_assigned_local_lan_endpoint_and_rejects_mismatches() {
            let temp = tempfile::tempdir().unwrap();
            let image = std::env::current_exe().unwrap();
            let config = temp.path().join("strata.json");
            std::fs::write(&config, b"{\"host\":\"0.0.0.0\",\"port\":18339}").unwrap();
            let networks = sysinfo::Networks::new_with_refreshed_list();
            let local_lan = networks
                .values()
                .flat_map(|network| network.ip_networks())
                .filter_map(|network| match network.addr {
                    std::net::IpAddr::V4(ip) if ip.is_private() && !ip.is_loopback() => Some(ip),
                    _ => None,
                })
                .chain(std::iter::once(std::net::Ipv4Addr::new(127, 0, 0, 2)))
                .find(|ip| std::net::TcpListener::bind((*ip, 0)).is_ok())
                .expect("test needs an assigned non-127.0.0.1 interface or loopback alias");
            let lan_profile = ServiceProfile {
                id: "lan-fixture".into(),
                name: "".into(),
                base_url: format!("http://{local_lan}:18339"),
                install_dir: temp.path().to_string_lossy().into(),
                config_path: config.to_string_lossy().into(),
                python_path: image.to_string_lossy().into(),
                managed: true,
            };
            let argv_without_host = vec![
                image.to_string_lossy().into_owned(),
                "-u".into(),
                "-m".into(),
                "serve.server".into(),
                "--engine".into(),
                "strata".into(),
                "--config".into(),
                config.to_string_lossy().into_owned(),
                "--port".into(),
                "18339".into(),
            ];
            // Wildcard config host (`0.0.0.0`) serves a verified local LAN profile URL.
            assert!(validate_arguments(&lan_profile, &image, &argv_without_host).is_ok());

            let mut argv_wildcard = argv_without_host.clone();
            argv_wildcard.extend(["--host".into(), "0.0.0.0".into()]);
            assert!(validate_arguments(&lan_profile, &image, &argv_wildcard).is_ok());

            let mut argv_exact_lan = argv_without_host.clone();
            argv_exact_lan.extend(["--host".into(), local_lan.to_string()]);
            assert!(validate_arguments(&lan_profile, &image, &argv_exact_lan).is_ok());

            // Concrete LAN listener must not claim a loopback-only profile URL.
            let mut loopback_profile = lan_profile.clone();
            loopback_profile.base_url = "http://127.0.0.1:18339".into();
            assert!(validate_arguments(&loopback_profile, &image, &argv_exact_lan).is_err());

            // Loopback-only listener must not claim a concrete LAN profile URL.
            let mut argv_loopback = argv_without_host.clone();
            argv_loopback.extend(["--host".into(), "127.0.0.1".into()]);
            assert!(validate_arguments(&lan_profile, &image, &argv_loopback).is_err());

            // IPv4 wildcard listener must not match an IPv6 management URL.
            let mut ipv6_profile = lan_profile;
            ipv6_profile.base_url = "http://[::1]:18339".into();
            assert!(validate_arguments(&ipv6_profile, &image, &argv_wildcard).is_err());
        }
        #[test]
        fn real_windows_venv_chain_matches_and_rejects_wrong_home_argv_and_image() {
            let python = crate::output("py", &["-c", "import sys; print(sys.executable)"]).unwrap();
            let temp = tempfile::tempdir().unwrap();
            let venv = temp.path().join(".venv");
            let mut create = Command::new(&python);
            create.args(["-m", "venv", "--without-pip"]).arg(&venv);
            crate::processes::hidden(&mut create);
            assert!(create.status().unwrap().success());
            let selected = venv.join("Scripts/python.exe");
            let cfg_path = venv.join("pyvenv.cfg");
            let original_cfg = std::fs::read_to_string(&cfg_path).unwrap();
            std::fs::create_dir(temp.path().join("serve")).unwrap();
            let config = temp.path().join("strata.json");
            std::fs::write(&config, b"{}").unwrap();
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            drop(listener);
            std::fs::write(
                temp.path().join("serve/server.py"),
                br#"import socket,sys,time,pathlib,os
port=int(sys.argv[sys.argv.index('--port')+1])
def bind():
    s=socket.socket();s.bind(('127.0.0.1',port));s.listen();return s
s=bind()
pathlib.Path('child.pid').write_text(str(os.getpid()))
pathlib.Path('ready').write_text('ready')
deadline=time.monotonic()+180
while time.monotonic()<deadline:
    if pathlib.Path('release').exists():
        pathlib.Path('release').unlink();s.close();pathlib.Path('released').write_text('ready')
        while not pathlib.Path('rebind').exists() and time.monotonic()<deadline: time.sleep(0.01)
        s=bind();pathlib.Path('rebound').write_text('ready')
    time.sleep(0.01)
"#,
            )
            .unwrap();
            let mut command = Command::new(&selected);
            command
                .current_dir(temp.path())
                .args(["-u", "-m", "serve.server", "--engine", "strata", "--config"])
                .arg(&config)
                .args(["--host", "127.0.0.1", "--port", &port.to_string()]);
            crate::processes::hidden(&mut command);
            let mut launcher = Fixture(command.spawn().unwrap());
            wait_for(&temp.path().join("ready"));
            let child_pid: u32 = std::fs::read_to_string(temp.path().join("child.pid"))
                .unwrap()
                .parse()
                .unwrap();
            // Keep a test-owned child guard even if validation fails midway.
            struct Cleanup(HANDLE);
            impl Drop for Cleanup {
                fn drop(&mut self) {
                    unsafe {
                        if WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT {
                            TerminateProcess(self.0, 1);
                        }
                        CloseHandle(self.0);
                    }
                }
            }
            let handle =
                unsafe { OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, child_pid) };
            assert!(!handle.is_null());
            let _cleanup = Cleanup(handle);
            let profile = ServiceProfile {
                id: "venv-fixture".into(),
                name: "".into(),
                base_url: format!("http://127.0.0.1:{port}"),
                install_dir: temp.path().to_string_lossy().into(),
                config_path: config.to_string_lossy().into(),
                python_path: selected.to_string_lossy().into(),
                managed: true,
            };
            assert!(
                launcher.0.try_wait().unwrap().is_none(),
                "venv launcher exited after writing fixture readiness"
            );
            assert_eq!(
                unsafe { WaitForSingleObject(handle, 0) },
                WAIT_TIMEOUT,
                "venv server exited after writing fixture readiness"
            );
            let address = std::net::SocketAddr::new(std::net::Ipv4Addr::LOCALHOST.into(), port);
            let connection =
                std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_secs(1))
                    .expect("ready fixture must accept a real loopback TCP connection");
            drop(connection);
            assert_eq!(
                listening_ids(port).unwrap(),
                vec![child_pid],
                "native listener table must identify the ready fixture's Python child"
            );
            let mut candidate = detect(&profile)
                .unwrap()
                .expect("ready TCP fixture missing from native owner-PID table");
            assert_eq!(candidate.pid, child_pid);
            assert_ne!(child_pid, launcher.0.id());
            assert!(same_path(&candidate.image, Path::new(&python)));
            assert_eq!(candidate.launcher.as_ref().unwrap().pid, launcher.0.id());
            assert!(candidate.belongs_to_owned_process(launcher.0.id()));
            assert!(candidate.belongs_to_owned_process(child_pid));
            assert!(!candidate.belongs_to_owned_process(std::process::id()));
            assert!(port_accepting(&profile).unwrap());
            let mut unknown = profile.clone();
            unknown.config_path = temp.path().join("unknown.json").to_string_lossy().into();
            assert!(detect(&unknown).is_err());
            assert!(port_accepting(&unknown).unwrap());
            candidate.revalidate(&profile).unwrap();
            let saved_command = candidate.command.clone();
            for executable in [&selected, &candidate.image.clone()] {
                let mut redirected = arguments(&saved_command).unwrap();
                redirected[0] = executable.to_string_lossy().into();
                candidate.command = redirected
                    .iter()
                    .map(|argument| format!("\"{argument}\""))
                    .collect::<Vec<_>>()
                    .join(" ");
                assert!(
                    validate_chain(&profile, &candidate, candidate.launcher.as_deref()).is_ok()
                );
                assert!(validate_chain(&profile, &candidate, None).is_err());
            }
            let mut redirected = arguments(&saved_command).unwrap();
            redirected[0] = std::env::current_exe().unwrap().to_string_lossy().into();
            candidate.command = redirected
                .iter()
                .map(|argument| format!("\"{argument}\""))
                .collect::<Vec<_>>()
                .join(" ");
            assert!(validate_chain(&profile, &candidate, candidate.launcher.as_deref()).is_err());
            candidate.command = saved_command.clone();
            candidate.command.push_str(" --no-open-browser");
            assert!(validate_chain(&profile, &candidate, candidate.launcher.as_deref()).is_err());
            candidate.command = saved_command;
            let mut wrong_argv = arguments(&candidate.command).unwrap();
            wrong_argv[0] = selected.to_string_lossy().into();
            assert!(validate_arguments(&profile, &candidate.image, &wrong_argv).is_ok());
            wrong_argv[0] = std::env::current_exe().unwrap().to_string_lossy().into();
            assert!(validate_arguments(&profile, &candidate.image, &wrong_argv).is_err());
            let saved_image = candidate.image.clone();
            candidate.image = std::env::current_exe().unwrap();
            assert!(validate_chain(&profile, &candidate, candidate.launcher.as_deref()).is_err());
            candidate.image = saved_image;
            let saved_parent_created = candidate.launcher.as_ref().unwrap().created;
            candidate.launcher.as_mut().unwrap().created = candidate.created;
            assert!(candidate.revalidate(&profile).is_err());
            candidate.launcher.as_mut().unwrap().created = saved_parent_created;
            std::fs::write(&cfg_path, format!("home = {}\n", temp.path().display())).unwrap();
            assert!(candidate.revalidate(&profile).is_err());
            std::fs::write(
                &cfg_path,
                format!("{original_cfg}\nbase-executable = {}\n", selected.display()),
            )
            .unwrap();
            assert!(candidate.revalidate(&profile).is_err());
            std::fs::write(&cfg_path, &original_cfg).unwrap();
            assert!(launcher.0.try_wait().unwrap().is_none());
            std::fs::write(temp.path().join("release"), b"release").unwrap();
            wait_for(&temp.path().join("released"));
            let replacement =
                std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).unwrap();
            assert!(candidate.revalidate(&profile).is_err());
            let mut callback_ran = false;
            assert!(candidate
                .stop_verified_tree(&profile, || {
                    callback_ran = true;
                    Ok(())
                })
                .is_err());
            assert!(
                !callback_ran,
                "must refuse before any HTTP unload or process termination"
            );
            assert!(launcher.0.try_wait().unwrap().is_none());
            assert_eq!(unsafe { WaitForSingleObject(handle, 0) }, WAIT_TIMEOUT);
            assert_eq!(replacement.local_addr().unwrap().port(), port);
            drop(replacement);
            std::fs::write(temp.path().join("rebind"), b"rebind").unwrap();
            wait_for(&temp.path().join("rebound"));
            candidate.stop_verified_tree(&profile, || Ok(())).unwrap();
            launcher.0.wait().unwrap();
            assert!(!port_accepting(&profile).unwrap());
        }
        #[test]
        fn external_fixture_failed_verification_stays_alive_and_verified_tree_stops_only_itself() {
            let python = crate::output("py", &["-c", "import sys; print(sys.executable)"])
                .expect("Python launcher is required for the isolated fixture");
            let temp = tempfile::tempdir().unwrap();
            std::fs::create_dir(temp.path().join("serve")).unwrap();
            let config = temp.path().join("strata.json");
            std::fs::write(&config, b"{}").unwrap();
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            drop(listener);
            std::fs::write(temp.path().join("serve/server.py"),b"import socket,subprocess,sys,time,pathlib\ns=socket.socket();s.bind(('127.0.0.1',int(sys.argv[sys.argv.index('--port')+1])));s.listen()\nc=subprocess.Popen([sys.executable,'-c','import time;time.sleep(60)'],creationflags=0x08000000)\npathlib.Path('child.pid').write_text(str(c.pid))\npathlib.Path('ready').write_text('ready')\ntime.sleep(60)\n").unwrap();
            let mut command = Command::new(&python);
            command
                .current_dir(temp.path())
                .args(["-u", "-m", "serve.server", "--engine", "strata", "--config"])
                .arg(&config)
                .args(["--host", "127.0.0.1", "--port", &port.to_string()]);
            crate::processes::hidden(&mut command);
            let mut server = Fixture(command.spawn().unwrap());
            wait_for(&temp.path().join("ready"));
            let child_pid: u32 = std::fs::read_to_string(temp.path().join("child.pid"))
                .unwrap()
                .parse()
                .unwrap();
            let child_handle = unsafe {
                OpenProcess(
                    PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE,
                    0,
                    child_pid,
                )
            };
            assert!(!child_handle.is_null());
            struct ChildHandle(HANDLE);
            impl Drop for ChildHandle {
                fn drop(&mut self) {
                    unsafe {
                        if WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT {
                            TerminateProcess(self.0, 1);
                        }
                        CloseHandle(self.0);
                    }
                }
            }
            let _child_cleanup = ChildHandle(child_handle);
            let mut unrelated = Command::new(&python);
            unrelated.args(["-c", "import time; time.sleep(60)"]);
            crate::processes::hidden(&mut unrelated);
            let mut unrelated = Fixture(unrelated.spawn().unwrap());
            let profile = ServiceProfile {
                id: "external-fixture".into(),
                name: "fixture".into(),
                base_url: format!("http://127.0.0.1:{port}"),
                install_dir: temp.path().to_string_lossy().into(),
                config_path: config.to_string_lossy().into(),
                python_path: python,
                managed: true,
            };
            let mut candidate = detect(&profile).unwrap().unwrap();
            assert_eq!(candidate.pid, server.0.id());
            assert!(candidate.created > 0);
            candidate.created += 1;
            assert!(candidate.revalidate(&profile).is_err());
            candidate.created -= 1;
            assert!(candidate
                .stop_verified_tree(&profile, || Err("fixture busy/auth refusal".into()))
                .is_err());
            assert!(server.0.try_wait().unwrap().is_none());
            assert_eq!(
                unsafe { WaitForSingleObject(child_handle, 0) },
                WAIT_TIMEOUT
            );
            let mut changed = profile.clone();
            changed.config_path = temp.path().join("missing.json").to_string_lossy().into();
            assert!(candidate.revalidate(&changed).is_err());
            candidate.stop_verified_tree(&profile, || Ok(())).unwrap();
            assert!(server.0.try_wait().unwrap().is_some());
            assert_eq!(
                unsafe { WaitForSingleObject(child_handle, 3000) },
                WAIT_OBJECT_0
            );
            assert!(unrelated.0.try_wait().unwrap().is_none());
            assert!(candidate.revalidate(&profile).is_err());
        }
        #[test]
        fn stop_verified_tree_falls_back_to_verified_terminate_when_set_quota_is_denied() {
            struct Cleanup(HANDLE);
            impl Drop for Cleanup {
                fn drop(&mut self) {
                    unsafe {
                        if WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT {
                            TerminateProcess(self.0, 1);
                        }
                        CloseHandle(self.0);
                    }
                }
            }
            let python = fixture_python();
            let temp = tempfile::tempdir().unwrap();
            std::fs::create_dir(temp.path().join("serve")).unwrap();
            let config = temp.path().join("strata.json");
            std::fs::write(&config, b"{}").unwrap();
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            drop(listener);
            std::fs::write(
                temp.path().join("serve/server.py"),
                r#"import ctypes,pathlib,socket,subprocess,sys,time
adv=ctypes.WinDLL('advapi32',use_last_error=True)
k32=ctypes.WinDLL('kernel32',use_last_error=True)
adv.ConvertStringSecurityDescriptorToSecurityDescriptorW.argtypes=[ctypes.c_wchar_p,ctypes.c_uint32,ctypes.POINTER(ctypes.c_void_p),ctypes.c_void_p]
adv.ConvertStringSecurityDescriptorToSecurityDescriptorW.restype=ctypes.c_int
adv.SetKernelObjectSecurity.argtypes=[ctypes.c_void_p,ctypes.c_uint32,ctypes.c_void_p]
adv.SetKernelObjectSecurity.restype=ctypes.c_int
k32.GetCurrentProcess.restype=ctypes.c_void_p
k32.LocalFree.argtypes=[ctypes.c_void_p]
sd=ctypes.c_void_p()
assert adv.ConvertStringSecurityDescriptorToSecurityDescriptorW('D:P(A;;0x00101001;;;WD)',1,ctypes.byref(sd),None),ctypes.get_last_error()
def restrict(handle):
    assert adv.SetKernelObjectSecurity(handle,4,sd),ctypes.get_last_error()
exiting=subprocess.Popen([sys.executable,'-c',"import pathlib,time\nwhile not pathlib.Path('unload').exists(): time.sleep(0.01)"],creationflags=0x08000000)
restrict(int(exiting._handle))
staying=subprocess.Popen([sys.executable,'-c','import time;time.sleep(90)'],creationflags=0x08000000)
restrict(int(staying._handle))
pathlib.Path('exiting.pid').write_text(str(exiting.pid))
pathlib.Path('staying.pid').write_text(str(staying.pid))
s=socket.socket();s.bind(('127.0.0.1',int(sys.argv[sys.argv.index('--port')+1])));s.listen()
restrict(k32.GetCurrentProcess())
pathlib.Path('ready').write_text('ready')
spawned=False
deadline=time.monotonic()+90
while time.monotonic()<deadline:
    if not spawned and pathlib.Path('spawn_late').exists():
        spawned=True
        late=subprocess.Popen([sys.executable,'-c','import time;time.sleep(90)'],creationflags=0x08000000)
        restrict(int(late._handle))
        pathlib.Path('late.pid').write_text(str(late.pid))
        late_exited=subprocess.Popen([sys.executable,'-c','pass'],creationflags=0x08000000)
        restrict(int(late_exited._handle))
        late_exited.wait()
        pathlib.Path('late-exited.pid').write_text(str(late_exited.pid))
    time.sleep(0.01)
"#,
            )
            .unwrap();
            let mut command = Command::new(&python);
            command
                .current_dir(temp.path())
                .args(["-u", "-m", "serve.server", "--engine", "strata", "--config"])
                .arg(&config)
                .args(["--host", "127.0.0.1", "--port", &port.to_string()]);
            crate::processes::hidden(&mut command);
            let mut server = Fixture(command.spawn().unwrap());
            wait_for(&temp.path().join("ready"));
            let exiting_pid: u32 = std::fs::read_to_string(temp.path().join("exiting.pid"))
                .unwrap()
                .parse()
                .unwrap();
            let staying_pid: u32 = std::fs::read_to_string(temp.path().join("staying.pid"))
                .unwrap()
                .parse()
                .unwrap();
            let open_stop = |pid: u32| {
                let handle = unsafe { OpenProcess(STOP_PROCESS_ACCESS, 0, pid) };
                assert!(!handle.is_null());
                Cleanup(handle)
            };
            let exiting_handle = open_stop(exiting_pid);
            let staying_handle = open_stop(staying_pid);
            let mut unrelated = Command::new(&python);
            unrelated.args(["-c", "import time;time.sleep(90)"]);
            crate::processes::hidden(&mut unrelated);
            let mut unrelated = Fixture(unrelated.spawn().unwrap());
            let _without_debug = WithoutDebugPrivilege::enter();
            for pid in [server.0.id(), exiting_pid, staying_pid] {
                let denied = unsafe { OpenProcess(JOB_PROCESS_ACCESS, 0, pid) };
                assert!(denied.is_null());
                assert_eq!(unsafe { GetLastError() }, ERROR_ACCESS_DENIED);
            }
            let profile = ServiceProfile {
                id: "restricted-quota-fixture".into(),
                name: "fixture".into(),
                base_url: format!("http://127.0.0.1:{port}"),
                install_dir: temp.path().to_string_lossy().into(),
                config_path: config.to_string_lossy().into(),
                python_path: python,
                managed: true,
            };
            let candidate = detect(&profile).unwrap().unwrap();
            assert!(candidate
                .stop_verified_tree(&profile, || Err("fixture busy/auth refusal".into()))
                .is_err());
            assert!(server.0.try_wait().unwrap().is_none());
            assert_eq!(
                unsafe { WaitForSingleObject(exiting_handle.0, 0) },
                WAIT_TIMEOUT
            );
            assert_eq!(
                unsafe { WaitForSingleObject(staying_handle.0, 0) },
                WAIT_TIMEOUT
            );
            assert!(unrelated.0.try_wait().unwrap().is_none());
            let mut late_cleanup: Option<Cleanup> = None;
            let mut late_exited_cleanup: Option<Cleanup> = None;
            candidate
                .stop_verified_tree(&profile, || {
                    std::fs::write(temp.path().join("unload"), b"unload").unwrap();
                    std::fs::write(temp.path().join("spawn_late"), b"late").unwrap();
                    wait_for(&temp.path().join("late.pid"));
                    wait_for(&temp.path().join("late-exited.pid"));
                    let late_pid: u32 = std::fs::read_to_string(temp.path().join("late.pid"))
                        .unwrap()
                        .parse()
                        .unwrap();
                    let late_exited_pid: u32 =
                        std::fs::read_to_string(temp.path().join("late-exited.pid"))
                            .unwrap()
                            .parse()
                            .unwrap();
                    late_cleanup = Some(open_stop(late_pid));
                    late_exited_cleanup = Some(open_stop(late_exited_pid));
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                    while unsafe { WaitForSingleObject(exiting_handle.0, 0) } == WAIT_TIMEOUT {
                        assert!(
                            std::time::Instant::now() < deadline,
                            "exiting child did not exit during before_stop"
                        );
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Ok(())
                })
                .unwrap();
            let late_handle = late_cleanup.as_ref().unwrap();
            let late_exited_handle = late_exited_cleanup.as_ref().unwrap();
            assert!(server.0.try_wait().unwrap().is_some());
            for process in [
                exiting_handle.0,
                staying_handle.0,
                late_handle.0,
                late_exited_handle.0,
            ] {
                assert_eq!(unsafe { WaitForSingleObject(process, 5000) }, WAIT_OBJECT_0);
            }
            assert!(!port_accepting(&profile).unwrap());
            assert!(unrelated.0.try_wait().unwrap().is_none());
        }
        #[test]
        fn stop_verified_tree_refuses_cleanly_when_terminate_access_is_also_denied() {
            let python = fixture_python();
            let temp = tempfile::tempdir().unwrap();
            std::fs::create_dir(temp.path().join("serve")).unwrap();
            let config = temp.path().join("strata.json");
            std::fs::write(&config, b"{}").unwrap();
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            drop(listener);
            std::fs::write(
                temp.path().join("serve/server.py"),
                r#"import ctypes,pathlib,socket,sys,time
adv=ctypes.WinDLL('advapi32',use_last_error=True)
k32=ctypes.WinDLL('kernel32',use_last_error=True)
adv.ConvertStringSecurityDescriptorToSecurityDescriptorW.argtypes=[ctypes.c_wchar_p,ctypes.c_uint32,ctypes.POINTER(ctypes.c_void_p),ctypes.c_void_p]
adv.ConvertStringSecurityDescriptorToSecurityDescriptorW.restype=ctypes.c_int
adv.SetKernelObjectSecurity.argtypes=[ctypes.c_void_p,ctypes.c_uint32,ctypes.c_void_p]
adv.SetKernelObjectSecurity.restype=ctypes.c_int
k32.GetCurrentProcess.restype=ctypes.c_void_p
sd=ctypes.c_void_p()
assert adv.ConvertStringSecurityDescriptorToSecurityDescriptorW('D:P(A;;0x00101000;;;WD)',1,ctypes.byref(sd),None),ctypes.get_last_error()
assert adv.SetKernelObjectSecurity(k32.GetCurrentProcess(),4,sd),ctypes.get_last_error()
s=socket.socket();s.bind(('127.0.0.1',int(sys.argv[sys.argv.index('--port')+1])));s.listen()
pathlib.Path('ready').write_text('ready')
time.sleep(90)
"#,
            )
            .unwrap();
            let mut command = Command::new(&python);
            command
                .current_dir(temp.path())
                .args(["-u", "-m", "serve.server", "--engine", "strata", "--config"])
                .arg(&config)
                .args(["--host", "127.0.0.1", "--port", &port.to_string()]);
            crate::processes::hidden(&mut command);
            let mut server = Fixture(command.spawn().unwrap());
            wait_for(&temp.path().join("ready"));
            let _without_debug = WithoutDebugPrivilege::enter();
            let denied = unsafe { OpenProcess(STOP_PROCESS_ACCESS, 0, server.0.id()) };
            if !denied.is_null() {
                unsafe {
                    CloseHandle(denied);
                }
                panic!("STOP_PROCESS_ACCESS unexpectedly succeeded despite restricted DACL");
            }
            assert_eq!(unsafe { GetLastError() }, ERROR_ACCESS_DENIED);
            let profile = ServiceProfile {
                id: "restricted-terminate-fixture".into(),
                name: "fixture".into(),
                base_url: format!("http://127.0.0.1:{port}"),
                install_dir: temp.path().to_string_lossy().into(),
                config_path: config.to_string_lossy().into(),
                python_path: python,
                managed: true,
            };
            let candidate = detect(&profile).unwrap().unwrap();
            let mut callback_ran = false;
            let error = candidate
                .stop_verified_tree(&profile, || {
                    callback_ran = true;
                    Ok(())
                })
                .unwrap_err();
            assert!(
                error.contains("无法取得已核验实例停止权限") && error.contains("拒绝"),
                "unexpected error: {error}"
            );
            assert!(!callback_ran);
            assert!(server.0.try_wait().unwrap().is_none());
            assert!(port_accepting(&profile).unwrap());
        }
    }
}
#[cfg(windows)]
pub use platform::*;
#[cfg(not(windows))]
pub struct VerifiedExternal {
    pub pid: u32,
    pub created: u64,
}
#[cfg(not(windows))]
pub fn detect(profile: &ServiceProfile) -> Result<Option<VerifiedExternal>, String> {
    if !port_accepting(profile)? {
        return Ok(None);
    }
    Err("此平台尚不支持外部服务身份核验与接管；已占用端口保持原状".into())
}
#[cfg(not(windows))]
impl VerifiedExternal {
    pub fn belongs_to_owned_process(&self, owned_pid: u32) -> bool {
        self.pid == owned_pid
    }
    pub fn revalidate(&self, _profile: &ServiceProfile) -> Result<(), String> {
        Err("不支持此平台接管".into())
    }
    pub fn stop_verified_tree(
        &self,
        _profile: &ServiceProfile,
        _before_stop: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        Err("不支持此平台接管".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn takeover_rejects_missing_busy_and_parallel_state() {
        let idle = serde_json::json!({"service":"strata","activity":{"in_flight":0}});
        let metrics = serde_json::json!({"live":{"state":"idle","queued":0}});
        assert!(ensure_idle(&idle, &metrics).is_ok());
        for status in [
            serde_json::json!({}),
            serde_json::json!({"service":"strata","activity":{"in_flight":1}}),
        ] {
            assert!(ensure_idle(&status, &metrics).is_err());
        }
        for live in [
            serde_json::json!({"state":"generating","queued":0}),
            serde_json::json!({"state":"idle","queued":1}),
            serde_json::json!({"state":"idle","queued":0,"running":1}),
            serde_json::json!({"state":"idle","queued":0,"waiting":1}),
        ] {
            assert!(ensure_idle(&idle, &serde_json::json!({"live":live})).is_err());
        }
    }
}
