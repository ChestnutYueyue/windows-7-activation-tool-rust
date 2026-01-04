//! API 模块 - 处理与远程服务器的通信

use anyhow::Result;
use serde::Deserialize;
use std::collections::HashMap;

/// API 密钥
const API_KEY: &str = "BORJMEijTAd7QKqqhHlOcDunm";

/// API 基础 URL
const API_BASE_URL: &str = "https://pidkey.com/ajax";

/// 翻译API响应
#[derive(Debug, Deserialize, Default)]
struct TranslateResponse {
    #[serde(rename = "responseData")]
    response_data: Option<TranslateData>,
}

#[derive(Debug, Deserialize, Default)]
struct TranslateData {
    #[serde(rename = "translatedText")]
    translated_text: Option<String>,
}

/// 使用免费翻译API将英文翻译为中文
async fn translate_to_chinese_async(client: &reqwest::Client, text: &str) -> String {
    // 如果文本为空或已经是中文，直接返回
    if text.is_empty() || text.chars().any(|c| c >= '\u{4e00}' && c <= '\u{9fff}') {
        return text.to_string();
    }
    
    // 使用 MyMemory 免费翻译 API
    let encoded_text = urlencoding::encode(text);
    let url = format!(
        "https://api.mymemory.translated.net/get?q={}&langpair=en|zh-CN",
        encoded_text
    );
    
    match client.get(&url).send().await {
        Ok(response) => {
            if let Ok(json) = response.json::<TranslateResponse>().await {
                if let Some(data) = json.response_data {
                    if let Some(translated) = data.translated_text {
                        if !translated.is_empty() && !translated.contains("INVALID") {
                            return translated;
                        }
                    }
                }
            }
        }
        Err(_) => {}
    }
    
    // 翻译失败时使用本地翻译表
    translate_to_chinese_local(text)
}

/// 本地翻译表（作为后备方案）
fn translate_to_chinese_local(text: &str) -> String {
    let translations: HashMap<&str, &str> = [
        // 密钥状态
        ("Valid", "有效"),
        ("Invalid", "无效"),
        ("Blocked", "已封锁"),
        ("Retail", "零售版"),
        ("OEM", "OEM版"),
        ("Volume", "批量版"),
        ("MAK", "多次激活密钥"),
        ("MSDN", "MSDN版"),
        // 激活状态
        ("Activated", "已激活"),
        ("Not Activated", "未激活"),
        ("Activation Required", "需要激活"),
        ("Phone Activation", "电话激活"),
        ("Online Activation", "在线激活"),
        // 错误信息
        ("Error", "错误"),
        ("Failed", "失败"),
        ("Success", "成功"),
        ("Limit exceeded", "请求次数超限"),
        ("Invalid key", "无效密钥"),
        ("Key blocked", "密钥已封锁"),
        ("Key not found", "密钥未找到"),
        // 密钥类型
        ("Windows 7", "Windows 7"),
        ("Ultimate", "旗舰版"),
        ("Professional", "专业版"),
        ("Home Premium", "家庭高级版"),
        ("Home Basic", "家庭基础版"),
        ("Enterprise", "企业版"),
        ("Starter", "入门版"),
        // 其他常见词汇
        ("remaining", "剩余"),
        ("count", "次数"),
        ("times", "次"),
        ("available", "可用"),
        ("unavailable", "不可用"),
        ("expired", "已过期"),
        ("permanently", "永久"),
        ("temporary", "临时"),
        ("blocked permanently", "永久封锁"),
        ("can be activated", "可以激活"),
        ("cannot be activated", "无法激活"),
        ("phone activation possible", "可电话激活"),
        ("online activation possible", "可在线激活"),
        ("activation count", "激活次数"),
        ("result", "结果"),
        ("status", "状态"),
        ("description", "描述"),
        ("Product Key", "产品密钥"),
        ("Installation ID", "安装 ID"),
        ("Confirmation ID", "确认 ID"),
    ].iter().cloned().collect();
    
    let mut result = text.to_string();
    for (en, zh) in translations.iter() {
        result = result.replace(en, zh);
    }
    result
}

/// 密钥验证响应
#[derive(Debug, Deserialize, Default)]
#[allow(dead_code)]
pub struct KeyCheckResponse {
    #[serde(default)]
    pub errorcode: Option<String>,
    #[serde(default)]
    pub result: Option<String>,
}

/// CID 响应
#[derive(Debug, Deserialize, Default)]
pub struct CidResponse {
    #[serde(default)]
    pub confirmation_id_no_dash: Option<String>,
    #[serde(default)]
    pub short_result: Option<String>,
    #[serde(default)]
    pub result: Option<String>,
}

/// API 客户端
pub struct ApiClient {
    client: reqwest::Client,
    api_key: String,
    retail_codes: HashMap<String, String>,
}

impl ApiClient {
    pub fn new() -> Result<Self> {
        Self::with_api_key(API_KEY)
    }

    pub fn with_api_key(api_key: &str) -> Result<Self> {
        let client = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()?;

        // 如果用户没有输入 API Key，使用默认值
        let api_key = if api_key.trim().is_empty() {
            API_KEY.to_string()
        } else {
            api_key.to_string()
        };

        let mut retail_codes = HashMap::new();
        retail_codes.insert(
            "0xC004C008".to_string(),
            "可以电话激活或者网页激活".to_string(),
        );
        retail_codes.insert(
            "0xC004C060".to_string(),
            "密钥已被封杀，不再可用".to_string(),
        );
        retail_codes.insert(
            "0xC004C020".to_string(),
            "密钥剩余次数暂时归0，可尝试电话激活".to_string(),
        );
        retail_codes.insert(
            "0xC004C003".to_string(),
            "密钥已被封杀，不再可用".to_string(),
        );
        retail_codes.insert(
            "0xC004C004".to_string(),
            "密钥被锁定，仅供特殊人群使用".to_string(),
        );

        Ok(Self {
            client,
            api_key,
            retail_codes,
        })
    }

    /// 检查密钥状态
    pub async fn check_key(&self, key: &str) -> Result<String> {
        // 移除密钥中的短横线
        let key_no_dash = key.replace("-", "");
        // URL 编码 API Key
        let encoded_api_key = urlencoding::encode(&self.api_key);
        let url = format!(
            "{}/pidms_api?keys={}&justgetdescription=0&apikey={}",
            API_BASE_URL, key_no_dash, encoded_api_key
        );
        
        let response = self
            .client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        
        // 检查是否有错误信息
        if text.contains("Limit exceeded") {
            return Ok("错误：API 请求次数已超限，请稍后再试".to_string());
        }
        
        if text.contains("verification") || text.contains("error") {
            return Ok(format!("API 错误：{}", text));
        }
        
        // 移除方括号
        let cleaned = text.replace('[', "").replace(']', "");
        
        let resp: KeyCheckResponse = serde_json::from_str(&cleaned).unwrap_or_default();

        if let Some(errorcode) = resp.errorcode {
            if !errorcode.is_empty() {
                let status = self
                    .retail_codes
                    .get(&errorcode)
                    .cloned()
                    .unwrap_or_else(|| format!("未知错误码: {}", errorcode));
                return Ok(format!("密钥状态：{}", status));
            }
        }
        
        // 如果有 result 字段，返回它
        if let Some(result) = resp.result {
            if !result.is_empty() {
                let translated = translate_to_chinese_async(&self.client, &result).await;
                return Ok(format!("密钥状态：{}", translated));
            }
        }

        let translated = translate_to_chinese_async(&self.client, &text).await;
        Ok(format!("API 响应：{}", translated))
    }

    /// 获取确认 ID (CID)
    pub async fn get_cid(&self, iid: &str) -> Result<CidResult> {
        // URL 编码 API Key
        let encoded_api_key = urlencoding::encode(&self.api_key);
        let url = format!(
            "{}/cidms_api?iids={}&justforcheck=0&apikey={}",
            API_BASE_URL, iid, encoded_api_key
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        // 移除方括号
        let cleaned = text.replace('[', "").replace(']', "");
        
        let resp: CidResponse = serde_json::from_str(&cleaned).unwrap_or_default();

        if let Some(cid) = resp.confirmation_id_no_dash {
            if !cid.is_empty() {
                return Ok(CidResult::Success(cid));
            }
        }

        let short_result = translate_to_chinese_async(&self.client, &resp.short_result.unwrap_or_default()).await;
        let result = translate_to_chinese_async(&self.client, &resp.result.unwrap_or_default()).await;
        let error_msg = format!("{}{}", short_result, result);
        Ok(CidResult::Error(error_msg))
    }
}

/// CID 获取结果
#[derive(Debug)]
pub enum CidResult {
    Success(String),
    Error(String),
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new().expect("Failed to create API client")
    }
}
