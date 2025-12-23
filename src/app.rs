use crate::logic::{convert_args, extract_first_lua_return, parse_response, send_soap_request};
use crate::types::{Action, ArgType, LogEntry, LuaArgEntry};
use crate::ui::simple_lua_highlight;
use base64::prelude::*;
use bsoap::{
    BatchJob, BatchJobEx, CloseJob, ExecuteScript, GetVersion, HelloWorld, Job, OpenJob, OpenJobEx,
    RenewLease, Script, Arguments, SoapBodyContent,
};
use chrono::Local;
use eframe::egui;
use image::ImageReader;
use std::io::Cursor;
use std::sync::mpsc;
use tokio::runtime::Runtime;
use uuid::Uuid;

#[derive(PartialEq)]
enum Tab {
    General,
    RenderingTesting,
}

pub struct SoapApp {
    host: String,
    port: i32,
    selected_tab: Tab,
    selected_action: Action,
    job_id: String,
    expiration: u32,
    script: String,
    args: Vec<LuaArgEntry>,
    runtime: Runtime,
    tx: mpsc::Sender<LogEntry>,
    rx: mpsc::Receiver<LogEntry>,
    logs: Vec<LogEntry>,
    show_about: bool,
    custom_ns1_enabled: bool,
    custom_ns1: String,
    // rendertab
    render_tx: mpsc::Sender<Result<(egui::ColorImage, std::time::Duration), String>>,
    render_rx: mpsc::Receiver<Result<(egui::ColorImage, std::time::Duration), String>>,
    render_texture: Option<egui::TextureHandle>,
    is_rendering: bool,
    render_error: Option<String>,
    render_width: u32,
    render_height: u32,
    render_success_msg: Option<String>,
}

impl SoapApp {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let (render_tx, render_rx) = mpsc::channel();
        Self {
            host: "127.0.0.1".to_string(),
            port: 64989,
            selected_tab: Tab::General,
            selected_action: Action::HelloWorld,
            job_id: Uuid::new_v4().to_string(),
            expiration: 120,
            script: "print('Hello World')".to_string(),
            args: vec![],
            runtime: Runtime::new().unwrap(),
            tx,
            rx,
            logs: vec![],
            show_about: false,
            custom_ns1_enabled: false,
            custom_ns1: "http://roblox.com/".to_string(),
            render_tx,
            render_rx,
            render_texture: None,
            is_rendering: false,
            render_error: None,
            render_width: 1024,
            render_height: 768,
            render_success_msg: None,
        }
    }

    fn send_request(&self) {
        let host = self.host.clone();
        let port = self.port;
        let action = self.selected_action;
        let job_id = self.job_id.clone();
        let expiration = self.expiration;
        let script_content = self.script.clone();
        let args = convert_args(&self.args);
        let tx = self.tx.clone();

        let ns1 = if self.custom_ns1_enabled {
            self.custom_ns1.clone()
        } else {
            "http://roblox.com/".to_string()
        };

        self.runtime.spawn(async move {
            let body = match action {
                Action::HelloWorld => SoapBodyContent::HelloWorld(HelloWorld {
                    data: Some("".to_string()),
                }),
                Action::GetVersion => SoapBodyContent::GetVersion(GetVersion {
                    data: Some("".to_string()),
                }),
                Action::OpenJob => SoapBodyContent::OpenJob(OpenJob {
                    job: Job {
                        id: job_id,
                        expiration_in_seconds: expiration,
                        cores: 1,
                    },
                    script: Script {
                        name: "Script".to_string(),
                        script: script_content,
                        arguments: Arguments { lua_values: args },
                    },
                }),
                Action::OpenJobEx => SoapBodyContent::OpenJobEx(OpenJobEx {
                    job: Job {
                        id: job_id,
                        expiration_in_seconds: expiration,
                        cores: 1,
                    },
                    script: Script {
                        name: "Script".to_string(),
                        script: script_content,
                        arguments: Arguments { lua_values: args },
                    },
                }),
                Action::BatchJob => SoapBodyContent::BatchJob(BatchJob {
                    job: Job {
                        id: job_id,
                        expiration_in_seconds: expiration,
                        cores: 1,
                    },
                    script: Script {
                        name: "Script".to_string(),
                        script: script_content,
                        arguments: Arguments { lua_values: args },
                    },
                }),
                Action::BatchJobEx => SoapBodyContent::BatchJobEx(BatchJobEx {
                    job: Job {
                        id: job_id,
                        expiration_in_seconds: expiration,
                        cores: 1,
                    },
                    script: Script {
                        name: "Script".to_string(),
                        script: script_content,
                        arguments: Arguments { lua_values: args },
                    },
                }),
                Action::CloseJob => SoapBodyContent::CloseJob(CloseJob { job_id }),
                Action::RenewLease => SoapBodyContent::RenewLease(RenewLease {
                    job_id,
                    expiration_in_seconds: expiration,
                }),
                Action::ExecuteScript => SoapBodyContent::ExecuteScript(ExecuteScript {
                    job_id,
                    script: Script {
                        name: "Script".to_string(),
                        script: script_content,
                        arguments: Arguments { lua_values: args },
                    },
                }),
            };

            let (result, duration) = send_soap_request(&host, port, body, ns1).await;
            let timestamp = Local::now().format("%H:%M:%S").to_string();
            let duration_str = format!("{:.2?}", duration);

            let (status, raw_response, parsed_result) = match result {
                bsoap::SoapResult::Success(bsoap::SuccessType::WithResult(s)) => {
                    let parsed = parse_response(&s);
                    ("Success".to_string(), s, parsed)
                }
                bsoap::SoapResult::Success(bsoap::SuccessType::NoResult) => {
                    ("Success (No Result)".to_string(), "".to_string(), None)
                }
                bsoap::SoapResult::InternalServerError => {
                    ("Internal Server Error".to_string(), "".to_string(), None)
                }
                bsoap::SoapResult::ConnectionError => {
                    ("Connection Error".to_string(), "".to_string(), None)
                }
                bsoap::SoapResult::BadRequest => ("Bad Request".to_string(), "".to_string(), None),
            };

            let _ = tx.send(LogEntry {
                timestamp,
                action,
                status,
                raw_response,
                parsed_result,
                show_raw: false,
                duration: duration_str,
            });
        });
    }

    fn render_test(&mut self) {
        self.is_rendering = true;
        self.render_error = None;
        self.render_texture = None;
        self.render_success_msg = None;

        let host = self.host.clone();
        let port = self.port;
        let job_id = Uuid::new_v4().to_string();
        let script_content = include_str!("resources/TestRender.lua").to_string();
        let tx = self.render_tx.clone();
        let width = self.render_width;
        let height = self.render_height;

        let ns1 = if self.custom_ns1_enabled {
            self.custom_ns1.clone()
        } else {
            "http://roblox.com/".to_string()
        };

        self.runtime.spawn(async move {
            let body = SoapBodyContent::BatchJobEx(BatchJobEx {
                job: Job {
                    id: job_id,
                    expiration_in_seconds: 120,
                    cores: 1,
                },
                script: Script {
                    name: "TestRender".to_string(),
                    script: script_content,
                    arguments: Arguments {
                        lua_values: vec![
                            bsoap::LuaValue {
                                valuetype: "LUA_TNUMBER".to_string(),
                                value: Some(width.to_string()),
                                table: None,
                            },
                            bsoap::LuaValue {
                                valuetype: "LUA_TNUMBER".to_string(),
                                value: Some(height.to_string()),
                                table: None,
                            },
                        ],
                    },
                },
            });

            let (result, duration) = send_soap_request(&host, port, body, ns1).await;

            let res = match result {
                bsoap::SoapResult::Success(bsoap::SuccessType::WithResult(s)) => {
                    if let Some(base64_str) = extract_first_lua_return(&s) {
                        match BASE64_STANDARD.decode(base64_str.trim()) {
                            Ok(bytes) => {
                                let reader_result = ImageReader::new(Cursor::new(bytes))
                                    .with_guessed_format();
                                
                                match reader_result {
                                    Ok(reader) => match reader.decode() {
                                        Ok(img) => {
                                            let size = [img.width() as usize, img.height() as usize];
                                            let image_buffer = img.to_rgba8();
                                            let pixels = image_buffer.as_flat_samples();
                                            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                                                size,
                                                pixels.as_slice(),
                                            );
                                            Ok((color_image, duration))
                                        }
                                        Err(e) => Err(format!("Failed to decode image: {}", e)),
                                    },
                                    Err(e) => Err(format!("Failed to guess image format: {}", e)),
                                }
                            }
                            Err(e) => Err(format!("Failed to decode base64: {}", e)),
                        }
                    } else {
                        Err("No result returned from script".to_string())
                    }
                }
                bsoap::SoapResult::Success(bsoap::SuccessType::NoResult) => {
                    Err("No result returned from SOAP".to_string())
                }
                _ => Err("SOAP Request Failed".to_string()),
            };

            let _ = tx.send(res);
        });
    }
}

impl eframe::App for SoapApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(msg) = self.rx.try_recv() {
            self.logs.push(msg);
        }

        while let Ok(res) = self.render_rx.try_recv() {
            self.is_rendering = false;
            match res {
                Ok((image, duration)) => {
                    self.render_texture =
                        Some(ctx.load_texture("render_result", image, Default::default()));
                    self.render_success_msg = Some(format!("Render succeeded in {:.2?}!", duration));
                }
                Err(e) => {
                    self.render_error = Some(e);
                }
            }
        }

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("soapui-rs");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("About").clicked() {
                        self.show_about = true;
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.selected_tab, Tab::General, "General");
                ui.selectable_value(
                    &mut self.selected_tab,
                    Tab::RenderingTesting,
                    "Rendering & Thumbnail Testing",
                );
            });
        });

        if self.show_about {
            egui::Window::new("About")
                .open(&mut self.show_about)
                .show(ctx, |ui| {
                    ui.label(format!("soapui-rs v{}", env!("CARGO_PKG_VERSION")));
                    ui.label(format!("Using bsoap v{}", bsoap::BSOAP_VER));
                    ui.separator();
                    ui.label("bitch we not from 63rd");
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.selected_tab {
                Tab::General => {
                    ui.horizontal(|ui| {
                ui.label("Host:");
                ui.text_edit_singleline(&mut self.host);
                ui.label("Port:");
                ui.add(egui::DragValue::new(&mut self.port));
            });

            ui.collapsing("Namespace Configuration", |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.custom_ns1_enabled, "Custom NS1");
                    if self.custom_ns1_enabled {
                        ui.text_edit_singleline(&mut self.custom_ns1);
                    }
                });
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Action:");
                egui::ComboBox::from_id_source("action_combo")
                    .selected_text(format!("{:?}", self.selected_action))
                    .show_ui(ui, |ui| {
                        for action in Action::all() {
                            ui.selectable_value(
                                &mut self.selected_action,
                                action,
                                format!("{:?}", action),
                            );
                        }
                    });
            });

            let show_job_id = matches!(
                self.selected_action,
                Action::OpenJob
                    | Action::OpenJobEx
                    | Action::BatchJob
                    | Action::BatchJobEx
                    | Action::CloseJob
                    | Action::RenewLease
                    | Action::ExecuteScript
            );

            let show_expiration = matches!(
                self.selected_action,
                Action::OpenJob
                    | Action::OpenJobEx
                    | Action::BatchJob
                    | Action::BatchJobEx
                    | Action::RenewLease
            );

            let show_script = matches!(
                self.selected_action,
                Action::OpenJob
                    | Action::OpenJobEx
                    | Action::BatchJob
                    | Action::BatchJobEx
                    | Action::ExecuteScript
            );

            let show_args = matches!(
                self.selected_action,
                Action::OpenJob
                    | Action::OpenJobEx
                    | Action::BatchJob
                    | Action::BatchJobEx
                    | Action::ExecuteScript
            );

            if show_job_id || show_expiration || show_script || show_args {
                ui.separator();
            }

            egui::ScrollArea::vertical()
                .id_source("input_scroll")
                .max_height(300.0)
                .show(ui, |ui| {
                    if show_job_id {
                        ui.horizontal(|ui| {
                            ui.label("Job ID:");
                            ui.text_edit_singleline(&mut self.job_id);
                            if ui.button("Generate UUID").clicked() {
                                self.job_id = Uuid::new_v4().to_string();
                            }
                        });
                    }

                    if show_expiration {
                        ui.horizontal(|ui| {
                            ui.label("Expiration (s):");
                            ui.add(egui::DragValue::new(&mut self.expiration));
                        });
                    }

                    if show_script {
                        ui.label("Script:");
                        let mut layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
                            let mut layout_job = egui::text::LayoutJob::default();
                            simple_lua_highlight(&mut layout_job, string, ui.visuals().dark_mode);
                            layout_job.wrap.max_width = wrap_width;
                            ui.fonts(|f| f.layout_job(layout_job))
                        };

                        ui.add(
                            egui::TextEdit::multiline(&mut self.script)
                                .desired_width(f32::INFINITY)
                                .desired_rows(10)
                                .code_editor()
                                .layouter(&mut layouter),
                        );
                    }

                    if show_args {
                        ui.separator();
                        ui.label("Arguments:");

                        let mut remove_idx = None;
                        for (i, arg) in self.args.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(format!("#{}:", i));
                                egui::ComboBox::from_id_source(format!("arg_type_{}", i))
                                    .selected_text(format!("{:?}", arg.arg_type))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut arg.arg_type,
                                            ArgType::String,
                                            "String",
                                        );
                                        ui.selectable_value(
                                            &mut arg.arg_type,
                                            ArgType::Number,
                                            "Number",
                                        );
                                        ui.selectable_value(
                                            &mut arg.arg_type,
                                            ArgType::Boolean,
                                            "Boolean",
                                        );
                                    });

                                match arg.arg_type {
                                    ArgType::Boolean => {
                                        let mut b = arg.value.to_lowercase() == "true";
                                        if ui.checkbox(&mut b, "").changed() {
                                            arg.value = b.to_string();
                                        }
                                    }
                                    ArgType::Number => {
                                        ui.text_edit_singleline(&mut arg.value);
                                    }
                                    ArgType::String => {
                                        ui.text_edit_singleline(&mut arg.value);
                                    }
                                }

                                if ui.button("X").clicked() {
                                    remove_idx = Some(i);
                                }
                            });
                        }

                        if let Some(i) = remove_idx {
                            self.args.remove(i);
                        }

                        if ui.button("Add Argument").clicked() {
                            self.args.push(LuaArgEntry {
                                arg_type: ArgType::String,
                                value: String::new(),
                            });
                        }
                    }
                });

            ui.separator();

            if ui.button("Send Request").clicked() {
                self.send_request();
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Logs:");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Clear Logs").clicked() {
                        self.logs.clear();
                    }
                });
            });

            egui::ScrollArea::vertical()
                .id_source("logs_scroll")
                .show(ui, |ui| {
                    for log in &mut self.logs {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "[{}] {:?} - {} ({})",
                                    log.timestamp, log.action, log.status, log.duration
                                ));
                                if !log.raw_response.is_empty() {
                                    if ui
                                        .button(if log.show_raw {
                                            "Hide Raw"
                                        } else {
                                            "Show Raw"
                                        })
                                        .clicked()
                                    {
                                        log.show_raw = !log.show_raw;
                                    }
                                }
                                if ui.button("Copy").clicked() {
                                    let text_to_copy = if log.show_raw {
                                        &log.raw_response
                                    } else {
                                        log.parsed_result.as_ref().unwrap_or(&log.raw_response)
                                    };
                                    ui.output_mut(|o| o.copied_text = text_to_copy.clone());
                                }
                            });

                            if log.show_raw {
                                ui.monospace(&log.raw_response);
                            } else if let Some(parsed) = &log.parsed_result {
                                ui.label(parsed);
                            }
                        });
                    }
                });
                }
                Tab::RenderingTesting => {
                    ui.label("Rendering & Thumbnail Testing");
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Host:");
                        ui.text_edit_singleline(&mut self.host);
                        ui.label("Port:");
                        ui.add(egui::DragValue::new(&mut self.port));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Width:");
                        ui.add(egui::DragValue::new(&mut self.render_width));
                        ui.label("Height:");
                        ui.add(egui::DragValue::new(&mut self.render_height));
                    });
                    ui.separator();

                    if self.is_rendering {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Rendering...");
                        });
                    } else {
                        if ui.button("FullBody").clicked() {
                            self.render_test();
                        }
                    }

                    if let Some(msg) = &self.render_success_msg {
                        ui.colored_label(egui::Color32::GREEN, msg);
                    }

                    if let Some(error) = &self.render_error {
                        ui.colored_label(egui::Color32::RED, format!("Error: {}", error));
                    }

                    if let Some(texture) = &self.render_texture {
                        ui.separator();
                        let max_size = ui.available_size();
                        let mut size = texture.size_vec2();
                        if size.x > max_size.x || size.y > max_size.y {
                            let scale = (max_size.x / size.x).min(max_size.y / size.y);
                            size *= scale;
                        }
                        ui.add(egui::Image::new(texture).fit_to_exact_size(size));
                    }
                }
            }
        });
    }
}
