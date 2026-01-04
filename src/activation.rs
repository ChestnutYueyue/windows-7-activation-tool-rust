//! 激活模块 - 处理 Windows 激活相关操作

use anyhow::Result;
use std::process::Command;

/// 激活管理器
pub struct ActivationManager;

impl ActivationManager {
    /// 安装产品密钥
    pub fn install_key(key: &str) -> Result<String> {
        let output = Command::new("cmd")
            .args([
                "/c",
                "cscript",
                "//nologo",
                "c:\\windows\\system32\\slmgr.vbs",
                "/ipk",
                key,
            ])
            .output()?;

        Ok(decode_output(&output.stdout))
    }

    /// 获取安装 ID (IID)
    pub fn get_installation_id() -> Result<String> {
        let output = Command::new("cmd")
            .args([
                "/c",
                "cscript",
                "//nologo",
                "c:\\windows\\system32\\slmgr.vbs",
                "/dti",
            ])
            .output()?;

        let result = decode_output(&output.stdout);
        // 提取 IID，移除 "安装 ID: " 前缀
        let iid = result
            .replace("安装 ID: ", "")
            .replace("Installation ID: ", "")
            .trim()
            .to_string();
        Ok(iid)
    }

    /// 使用确认 ID 激活
    pub fn activate_with_cid(cid: &str) -> Result<String> {
        let output = Command::new("cmd")
            .args([
                "/c",
                "cscript",
                "//nologo",
                "c:\\windows\\system32\\slmgr.vbs",
                "/atp",
                cid,
            ])
            .output()?;

        Ok(decode_output(&output.stdout))
    }

    /// 检查激活状态
    pub fn check_activation_status() -> Result<String> {
        let output = Command::new("cmd")
            .args([
                "/c",
                "cscript",
                "//nologo",
                "c:\\windows\\system32\\slmgr.vbs",
                "/xpr",
            ])
            .output()?;

        Ok(decode_output(&output.stdout))
    }
}

/// 解码命令输出（处理中文编码）
/// Windows 中文系统的命令行输出使用 GBK 编码
fn decode_output(bytes: &[u8]) -> String {
    // Windows 中文系统使用 GBK 编码
    let (decoded, _, _) = encoding_rs::GBK.decode(bytes);
    decoded.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_output() {
        let test_bytes = b"Hello World";
        assert_eq!(decode_output(test_bytes), "Hello World");
    }
}
