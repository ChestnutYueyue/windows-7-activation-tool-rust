//! UI 模块 - 使用 iced 0.14 构建图形界面

use crate::activation::ActivationManager;
use crate::api::{ApiClient, CidResult};
use iced::widget::{button, column, container, row, scrollable, text, text_input, Column};
use iced::{border, Element, Length, Task, Color};

/// 应用程序消息
#[derive(Debug, Clone)]
pub enum Message {
    /// 密钥输入改变
    KeyInputChanged(String),
    /// API Key 输入改变
    ApiKeyInputChanged(String),
    /// 检查密钥
    CheckKey,
    /// 密钥检查完成
    KeyCheckCompleted(Result<String, String>),
    /// 开始激活
    StartActivation,
    /// 安装密钥完成
    KeyInstalled(Result<String, String>),
    /// 获取 IID 完成
    IidObtained(Result<String, String>),
    /// 获取 CID 完成
    CidObtained(Result<CidResultWrapper, String>),
    /// 激活完成
    ActivationCompleted(Result<String, String>),
    /// 状态检查完成
    StatusChecked(Result<String, String>),
    /// 打开 API Key 页面
    OpenApiKeyPage,
}

/// CID 结果包装器（用于 Clone）
#[derive(Debug, Clone)]
pub enum CidResultWrapper {
    Success(String),
    Error(String),
}

impl From<CidResult> for CidResultWrapper {
    fn from(result: CidResult) -> Self {
        match result {
            CidResult::Success(cid) => CidResultWrapper::Success(cid),
            CidResult::Error(err) => CidResultWrapper::Error(err),
        }
    }
}

/// 应用程序状态
pub struct App {
    /// 密钥输入
    key_input: String,
    /// API Key 输入
    api_key: String,
    /// 日志信息
    log_messages: Vec<String>,
    /// 是否正在激活
    is_processing: bool,
    /// 是否正在检查密钥
    is_checking: bool,
    /// 当前 IID
    current_iid: Option<String>,
    /// 当前 CID
    current_cid: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            key_input: String::new(),
            api_key: String::new(),
            log_messages: vec!["欢迎使用 Windows 7 电话激活工具 (Rust 版)".to_string()],
            is_processing: false,
            is_checking: false,
            current_iid: None,
            current_cid: None,
        }
    }
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        (Self::default(), Task::none())
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::KeyInputChanged(value) => {
                self.key_input = value;
                Task::none()
            }

            Message::ApiKeyInputChanged(value) => {
                self.api_key = value;
                Task::none()
            }

            Message::CheckKey => {
                if self.key_input.trim().is_empty() {
                    self.log_messages.push("密钥输入为空！".to_string());
                    return Task::none();
                }

                self.is_checking = true;
                self.log_messages.push("正在检查密钥...".to_string());
                
                let key = self.key_input.clone();
                let api_key = self.api_key.clone();
                Task::perform(
                    async move {
                        let client = ApiClient::with_api_key(&api_key).map_err(|e| e.to_string())?;
                        client.check_key(&key).await.map_err(|e| e.to_string())
                    },
                    |result| Message::KeyCheckCompleted(result),
                )
            }

            Message::KeyCheckCompleted(result) => {
                self.is_checking = false;
                match result {
                    Ok(msg) => {
                        self.log_messages.push("请求远程服务器成功！".to_string());
                        self.log_messages.push(msg);
                    }
                    Err(err) => {
                        self.log_messages.push(format!("错误: {}", err));
                    }
                }
                Task::none()
            }

            Message::StartActivation => {
                if self.key_input.trim().is_empty() {
                    self.log_messages.push("密钥输入为空！".to_string());
                    return Task::none();
                }

                self.is_processing = true;
                self.log_messages.clear();
                self.log_messages.push("开始激活流程...".to_string());
                
                let key = self.key_input.clone();
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            ActivationManager::install_key(&key)
                                .map_err(|e| e.to_string())
                        })
                        .await
                        .map_err(|e| e.to_string())?
                    },
                    |result| Message::KeyInstalled(result),
                )
            }

            Message::KeyInstalled(result) => {
                match result {
                    Ok(msg) => {
                        self.log_messages.push(format!("安装密钥: {}", msg));
                        // 继续获取 IID
                        return Task::perform(
                            async move {
                                tokio::task::spawn_blocking(|| {
                                    ActivationManager::get_installation_id()
                                        .map_err(|e| e.to_string())
                                })
                                .await
                                .map_err(|e| e.to_string())?
                            },
                            |result| Message::IidObtained(result),
                        );
                    }
                    Err(err) => {
                        self.is_processing = false;
                        self.log_messages.push(format!("安装密钥失败: {}", err));
                    }
                }
                Task::none()
            }

            Message::IidObtained(result) => {
                match result {
                    Ok(iid) => {
                        self.current_iid = Some(iid.clone());
                        self.log_messages.push(format!("安装 ID: {}", iid));
                        self.log_messages.push("正在获取确认 ID...".to_string());
                        
                        let api_key = self.api_key.clone();
                        // 获取 CID
                        return Task::perform(
                            async move {
                                let client = ApiClient::with_api_key(&api_key).map_err(|e| e.to_string())?;
                                let result = client.get_cid(&iid).await.map_err(|e| e.to_string())?;
                                Ok(CidResultWrapper::from(result))
                            },
                            |result| Message::CidObtained(result),
                        );
                    }
                    Err(err) => {
                        self.is_processing = false;
                        self.log_messages.push(format!("获取安装 ID 失败: {}", err));
                    }
                }
                Task::none()
            }

            Message::CidObtained(result) => {
                match result {
                    Ok(cid_result) => {
                        self.log_messages.push("请求远程服务器成功！".to_string());
                        match cid_result {
                            CidResultWrapper::Success(cid) => {
                                self.current_cid = Some(cid.clone());
                                self.log_messages.push(format!("确认 ID: {}", cid));
                                
                                // 使用 CID 激活
                                return Task::perform(
                                    async move {
                                        tokio::task::spawn_blocking(move || {
                                            ActivationManager::activate_with_cid(&cid)
                                                .map_err(|e| e.to_string())
                                        })
                                        .await
                                        .map_err(|e| e.to_string())?
                                    },
                                    |result| Message::ActivationCompleted(result),
                                );
                            }
                            CidResultWrapper::Error(err) => {
                                self.is_processing = false;
                                self.log_messages.push(format!("获取确认 ID 失败: {}", err));
                            }
                        }
                    }
                    Err(err) => {
                        self.is_processing = false;
                        self.log_messages.push(format!("请求失败: {}", err));
                    }
                }
                Task::none()
            }

            Message::ActivationCompleted(result) => {
                match result {
                    Ok(msg) => {
                        self.log_messages.push(format!("激活结果: {}", msg));
                        // 检查激活状态
                        return Task::perform(
                            async move {
                                tokio::task::spawn_blocking(|| {
                                    ActivationManager::check_activation_status()
                                        .map_err(|e| e.to_string())
                                })
                                .await
                                .map_err(|e| e.to_string())?
                            },
                            |result| Message::StatusChecked(result),
                        );
                    }
                    Err(err) => {
                        self.is_processing = false;
                        self.log_messages.push(format!("激活失败: {}", err));
                    }
                }
                Task::none()
            }

            Message::StatusChecked(result) => {
                self.is_processing = false;
                match result {
                    Ok(msg) => {
                        self.log_messages.push(format!("激活状态: {}", msg));
                    }
                    Err(err) => {
                        self.log_messages.push(format!("检查状态失败: {}", err));
                    }
                }
                Task::none()
            }

            Message::OpenApiKeyPage => {
                let _ = open::that("https://pidkey.com/myaccount");
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        // 产品密钥输入行：标签 + 输入框
        let key_label = text("产品密钥：")
            .size(14)
            .color(Color::from_rgb(0.7, 0.8, 1.0)); // 浅蓝色标签
        
        let input_style = |theme: &iced::Theme, status: text_input::Status| {
            let mut style = text_input::default(theme, status);
            style.border = border::rounded(6).color(Color::from_rgb(0.4, 0.4, 0.5)).width(1.0);
            style.background = iced::Background::Color(Color::from_rgba(0.2, 0.2, 0.25, 0.9));
            style.value = Color::WHITE;
            style.placeholder = Color::from_rgb(0.5, 0.5, 0.6);
            style
        };

        let key_input = text_input("", &self.key_input)
            .on_input(Message::KeyInputChanged)
            .padding(6)
            .width(Length::Fill)
            .style(input_style);
        
        let key_row = row![key_label, key_input]
            .spacing(5)
            .align_y(iced::Alignment::Center);

        // API Key 输入行
        let link_style = |_theme: &iced::Theme, _status: button::Status| {
            button::Style {
                background: None,
                text_color: Color::from_rgb(0.5, 0.7, 1.0), // 浅蓝色链接
                ..Default::default()
            }
        };

        let api_key_label = button(
            text("API Key：")
                .size(14)
        )
            .on_press(Message::OpenApiKeyPage)
            .padding(0)
            .style(link_style);
        
        let api_key_input = text_input("点击左侧APIKey跳转网址 获取API Key", &self.api_key)
            .on_input(Message::ApiKeyInputChanged)
            .padding(6)
            .width(Length::Fill)
            .style(input_style);
        
        let api_key_row = row![api_key_label, api_key_input]
            .spacing(5)
            .align_y(iced::Alignment::Center);

        // 按钮区域：两个蓝色圆角按钮并排占满宽度
        let button_style = |theme: &iced::Theme, status: button::Status| {
            let mut style = button::primary(theme, status);
            style.border = border::rounded(6);
            style
        };

        let check_button = button(
            text("检查密钥")
                .size(14)
                .center()
        )
            .on_press_maybe(if self.is_checking { None } else { Some(Message::CheckKey) })
            .padding([8, 15])
            .width(Length::FillPortion(1))
            .style(button_style);

        let activate_button = button(
            text("激活")
                .size(14)
                .center()
        )
            .on_press_maybe(if self.is_processing { None } else { Some(Message::StartActivation) })
            .padding([8, 15])
            .width(Length::FillPortion(1))
            .style(button_style);

        let buttons = row![check_button, activate_button]
            .spacing(8)
            .width(Length::Fill);

        // 日志区域：浅绿色文字，深色背景
        let log_content: Column<Message> = self
            .log_messages
            .iter()
            .fold(Column::new().spacing(2), |column, msg| {
                column.push(
                    text(msg)
                        .size(12)
                        .color(Color::from_rgb(0.4, 0.9, 0.4)) // 浅绿色文字
                )
            });

        // 深色背景的日志容器
        let log_style = |_theme: &iced::Theme| {
            container::Style {
                border: border::rounded(6).color(Color::from_rgb(0.4, 0.4, 0.5)).width(1.0),
                background: Some(iced::Background::Color(Color::from_rgba(0.1, 0.1, 0.12, 0.9))),
                ..Default::default()
            }
        };

        let log_area = container(
            scrollable(log_content)
                .height(Length::Fill)
                .width(Length::Fill),
        )
        .padding(6)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(log_style);

        // 主布局
        let content = column![
            key_row,
            api_key_row,
            buttons,
            log_area,
        ]
        .spacing(8)
        .padding(10);

        // 深色背景样式
        let main_style = |_theme: &iced::Theme| {
            container::Style {
                background: Some(iced::Background::Color(Color::from_rgb(0.15, 0.15, 0.18))),
                ..Default::default()
            }
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(main_style)
            .into()
    }
}
