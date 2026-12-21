use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::raw::c_char;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

struct FsTable {
    handles: HashMap<i64, File>,
    next_id: i64,
}

fn table() -> &'static Mutex<FsTable> {
    static TABLE: OnceLock<Mutex<FsTable>> = OnceLock::new();
    TABLE.get_or_init(|| {
        Mutex::new(FsTable {
            handles: HashMap::new(),
            next_id: 1,
        })
    })
}

unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> &'a str {
    if ptr.is_null() {
        return "";
    }
    CStr::from_ptr(ptr).to_str().unwrap_or("")
}

fn into_cstr(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("").unwrap())
        .into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn gs_str_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}

#[no_mangle]
pub unsafe extern "C" fn gs_zson_eval_file(
    path: *const c_char,
    params_json: *const c_char,
) -> *mut c_char {
    let path_str = cstr_to_str(path);
    let params_str = cstr_to_str(params_json);
    let mut overrides = std::collections::BTreeMap::new();
    if !params_str.trim().is_empty() {
        if let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(params_str) {
            for (k, v) in map {
                overrides.insert(k, v);
            }
        }
    }
    let opts = z_compiler::zson::ZsonEvalOptions::default();
    match z_compiler::zson::eval_zson_file(Path::new(path_str), &overrides, &opts) {
        Ok(val) => into_cstr(serde_json::to_string(&val).unwrap_or_default()),
        Err(_) => into_cstr(String::new()),
    }
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_open(path: *const c_char, mode: *const c_char) -> i64 {
    let path = cstr_to_str(path);
    let mode = cstr_to_str(mode);
    let mut opts = OpenOptions::new();
    match mode {
        "r" => {
            opts.read(true);
        }
        "w" => {
            opts.write(true).create(true).truncate(true);
        }
        "a" => {
            opts.write(true).create(true).append(true);
        }
        "rw" => {
            opts.read(true).write(true).create(true);
        }
        _ => return -1,
    }
    let Ok(file) = opts.open(path) else {
        return -1;
    };
    let mut tbl = table().lock().unwrap();
    let id = tbl.next_id;
    tbl.next_id += 1;
    tbl.handles.insert(id, file);
    id
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_read_all(handle: i64) -> *mut c_char {
    let mut tbl = table().lock().unwrap();
    let Some(file) = tbl.handles.get_mut(&handle) else {
        return into_cstr(String::new());
    };
    let mut buf = String::new();
    let _ = file.read_to_string(&mut buf);
    into_cstr(buf)
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_read(handle: i64, max_bytes: i64) -> *mut c_char {
    let mut tbl = table().lock().unwrap();
    let Some(file) = tbl.handles.get_mut(&handle) else {
        return into_cstr(String::new());
    };
    let mut buf = vec![0u8; max_bytes.max(0) as usize];
    let n = file.read(&mut buf).unwrap_or(0);
    buf.truncate(n);
    into_cstr(String::from_utf8_lossy(&buf).into_owned())
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_write(handle: i64, data: *const c_char) -> i64 {
    let data = cstr_to_str(data);
    let mut tbl = table().lock().unwrap();
    let Some(file) = tbl.handles.get_mut(&handle) else {
        return -1;
    };
    file.write(data.as_bytes()).map(|n| n as i64).unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_read_bytes(handle: i64, buf_ptr: i64, max_bytes: i64) -> i64 {
    if buf_ptr == 0 || max_bytes <= 0 {
        return 0;
    }
    let mut tbl = table().lock().unwrap();
    let Some(file) = tbl.handles.get_mut(&handle) else {
        return -1;
    };
    let slice = std::slice::from_raw_parts_mut(buf_ptr as *mut u8, max_bytes as usize);
    file.read(slice).map(|n| n as i64).unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_write_bytes(handle: i64, buf_ptr: i64, len: i64) -> i64 {
    if buf_ptr == 0 || len <= 0 {
        return 0;
    }
    let mut tbl = table().lock().unwrap();
    let Some(file) = tbl.handles.get_mut(&handle) else {
        return -1;
    };
    let slice = std::slice::from_raw_parts(buf_ptr as *const u8, len as usize);
    file.write(slice).map(|n| n as i64).unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_flush(handle: i64) -> bool {
    let mut tbl = table().lock().unwrap();
    let Some(file) = tbl.handles.get_mut(&handle) else {
        return false;
    };
    file.flush().is_ok()
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_close(handle: i64) -> bool {
    let mut tbl = table().lock().unwrap();
    tbl.handles.remove(&handle).is_some()
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_exists(path: *const c_char) -> bool {
    Path::new(cstr_to_str(path)).exists()
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_remove(path: *const c_char) -> bool {
    fs::remove_file(cstr_to_str(path)).is_ok()
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_rename(from: *const c_char, to: *const c_char) -> bool {
    fs::rename(cstr_to_str(from), cstr_to_str(to)).is_ok()
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_mtime(path: *const c_char) -> i64 {
    fs::metadata(cstr_to_str(path))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_is_dir(path: *const c_char) -> bool {
    Path::new(cstr_to_str(path)).is_dir()
}

#[no_mangle]
pub unsafe extern "C" fn gs_fs_list_dir(path: *const c_char) -> *mut c_char {
    let mut entries = Vec::new();
    if let Ok(rd) = fs::read_dir(cstr_to_str(path)) {
        for entry in rd.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                entries.push(name.to_string());
            }
        }
    }
    entries.sort();
    into_cstr(entries.join("\n"))
}

#[no_mangle]
pub unsafe extern "C" fn gs_process_exec(command: *const c_char, cwd: *const c_char) -> i64 {
    let cmd = cstr_to_str(command);
    let dir = cstr_to_str(cwd);
    let mut proc = std::process::Command::new("sh");
    proc.arg("-c").arg(cmd);
    if !dir.is_empty() {
        proc.current_dir(dir);
    }
    proc.status()
        .ok()
        .and_then(|s| s.code())
        .map(|c| c as i64)
        .unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn gs_process_output(command: *const c_char, cwd: *const c_char) -> *mut c_char {
    let cmd = cstr_to_str(command);
    let dir = cstr_to_str(cwd);
    let mut proc = std::process::Command::new("sh");
    proc.arg("-c").arg(cmd);
    if !dir.is_empty() {
        proc.current_dir(dir);
    }
    let out = proc
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    into_cstr(out)
}

#[no_mangle]
pub unsafe extern "C" fn gs_str_format_integer(value: f64) -> *mut c_char {
    into_cstr(format!("{}", value.round() as i64))
}

#[no_mangle]
pub unsafe extern "C" fn gs_str_hash_fnv1a(value: *const c_char) -> f64 {
    let bytes = cstr_to_str(value).as_bytes();
    let mut hash: u32 = 2166136261;
    for &b in bytes {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash as f64
}
