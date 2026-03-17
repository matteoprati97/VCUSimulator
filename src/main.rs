#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use peak_can::bus::UsbBus;
use peak_can::socket::usb::UsbCanSocket;
use peak_can::socket::{Baudrate, CanFrame, MessageType, SendCan};
use std::time::{Duration, Instant};

const CAN_ID_VEHICLE_EXT: u32 = 0x700;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UsbChannelChoice {
    Usb1,
    Usb2,
    Usb3,
    Usb4,
    Usb5,
    Usb6,
    Usb7,
    Usb8,
    Usb9,
    Usb10,
    Usb11,
    Usb12,
    Usb13,
    Usb14,
    Usb15,
    Usb16,
}

impl UsbChannelChoice {
    const ALL: [Self; 16] = [
        Self::Usb1,
        Self::Usb2,
        Self::Usb3,
        Self::Usb4,
        Self::Usb5,
        Self::Usb6,
        Self::Usb7,
        Self::Usb8,
        Self::Usb9,
        Self::Usb10,
        Self::Usb11,
        Self::Usb12,
        Self::Usb13,
        Self::Usb14,
        Self::Usb15,
        Self::Usb16,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Usb1 => "USB1",
            Self::Usb2 => "USB2",
            Self::Usb3 => "USB3",
            Self::Usb4 => "USB4",
            Self::Usb5 => "USB5",
            Self::Usb6 => "USB6",
            Self::Usb7 => "USB7",
            Self::Usb8 => "USB8",
            Self::Usb9 => "USB9",
            Self::Usb10 => "USB10",
            Self::Usb11 => "USB11",
            Self::Usb12 => "USB12",
            Self::Usb13 => "USB13",
            Self::Usb14 => "USB14",
            Self::Usb15 => "USB15",
            Self::Usb16 => "USB16",
        }
    }

    fn to_bus(self) -> UsbBus {
        match self {
            Self::Usb1 => UsbBus::USB1,
            Self::Usb2 => UsbBus::USB2,
            Self::Usb3 => UsbBus::USB3,
            Self::Usb4 => UsbBus::USB4,
            Self::Usb5 => UsbBus::USB5,
            Self::Usb6 => UsbBus::USB6,
            Self::Usb7 => UsbBus::USB7,
            Self::Usb8 => UsbBus::USB8,
            Self::Usb9 => UsbBus::USB9,
            Self::Usb10 => UsbBus::USB10,
            Self::Usb11 => UsbBus::USB11,
            Self::Usb12 => UsbBus::USB12,
            Self::Usb13 => UsbBus::USB13,
            Self::Usb14 => UsbBus::USB14,
            Self::Usb15 => UsbBus::USB15,
            Self::Usb16 => UsbBus::USB16,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BaudrateChoice {
    K50,
    K125,
    K250,
    K500,
    K1000,
}

impl BaudrateChoice {
    const ALL: [Self; 5] = [Self::K50, Self::K125, Self::K250, Self::K500, Self::K1000];

    fn label(self) -> &'static str {
        match self {
            Self::K50 => "50 kbit/s",
            Self::K125 => "125 kbit/s",
            Self::K250 => "250 kbit/s",
            Self::K500 => "500 kbit/s",
            Self::K1000 => "1 Mbit/s",
        }
    }

    fn to_baudrate(self) -> Baudrate {
        match self {
            Self::K50 => Baudrate::Baud50K,
            Self::K125 => Baudrate::Baud125K,
            Self::K250 => Baudrate::Baud250K,
            Self::K500 => Baudrate::Baud500K,
            Self::K1000 => Baudrate::Baud1M,
        }
    }
}

struct VcuSimulatorApp {
    rpm_min: u16,
    rpm_max: u16,
    rpm_value: u16,
    sweep_active: bool,
    sweep_step_rpm: u16,
    sweep_period_ms: u64,
    sweep_direction_up: bool,
    last_sweep_step_time: Instant,
    gear: u8,
    battery_mv: u16,
    vehicle_light: u8,
    tx_period_ms: u64,
    auto_transmit: bool,
    selected_channel: UsbChannelChoice,
    selected_baudrate: BaudrateChoice,
    socket: Option<UsbCanSocket>,
    last_tx_time: Instant,
    sent_frames: u64,
    status_text: String,
    status_is_error: bool,
    last_payload: [u8; 8],
}

impl Default for VcuSimulatorApp {
    fn default() -> Self {
        Self {
            rpm_min: 2000,
            rpm_max: 12000,
            rpm_value: 2000,
            sweep_active: false,
            sweep_step_rpm: 100,
            sweep_period_ms: 50,
            sweep_direction_up: true,
            last_sweep_step_time: Instant::now(),
            gear: 0,
            battery_mv: 12000,
            vehicle_light: 0,
            tx_period_ms: 50,
            auto_transmit: true,
            selected_channel: UsbChannelChoice::Usb1,
            selected_baudrate: BaudrateChoice::K50,
            socket: None,
            last_tx_time: Instant::now(),
            sent_frames: 0,
            status_text: "Non connesso".to_owned(),
            status_is_error: false,
            last_payload: [0; 8],
        }
    }
}

impl VcuSimulatorApp {
    fn set_info(&mut self, text: impl Into<String>) {
        self.status_text = text.into();
        self.status_is_error = false;
    }

    fn set_error(&mut self, text: impl Into<String>) {
        self.status_text = text.into();
        self.status_is_error = true;
    }

    fn connect(&mut self) {
        if self.socket.is_some() {
            return;
        }

        match UsbCanSocket::open(
            self.selected_channel.to_bus(),
            self.selected_baudrate.to_baudrate(),
        ) {
            Ok(socket) => {
                self.socket = Some(socket);
                self.last_tx_time = Instant::now();
                self.set_info(format!(
                    "Connesso su {} @ {}",
                    self.selected_channel.label(),
                    self.selected_baudrate.label()
                ));
            }
            Err(err) => {
                self.set_error(format!("Connessione PCAN fallita: {err}"));
            }
        }
    }

    fn disconnect(&mut self) {
        self.socket = None;
        self.set_info("Disconnesso");
    }

    fn normalize_limits(&mut self) {
        if self.rpm_min > self.rpm_max {
            std::mem::swap(&mut self.rpm_min, &mut self.rpm_max);
        }
        self.rpm_value = self.rpm_value.clamp(self.rpm_min, self.rpm_max);
        self.gear = self.gear.min(9);
        self.sweep_step_rpm = self.sweep_step_rpm.max(1);
        self.sweep_period_ms = self.sweep_period_ms.max(10);
    }

    fn reset_sweep_to_min(&mut self) {
        self.rpm_value = self.rpm_min;
        self.sweep_direction_up = true;
        self.last_sweep_step_time = Instant::now();
    }

    fn tick_sweep(&mut self) {
        if !self.sweep_active {
            return;
        }
        if self.rpm_min == self.rpm_max {
            self.rpm_value = self.rpm_min;
            return;
        }
        if self.last_sweep_step_time.elapsed() < Duration::from_millis(self.sweep_period_ms) {
            return;
        }

        self.last_sweep_step_time = Instant::now();
        let step = self.sweep_step_rpm.max(1);

        if self.sweep_direction_up {
            let next = self.rpm_value.saturating_add(step);
            if next >= self.rpm_max {
                self.rpm_value = self.rpm_max;
                self.sweep_direction_up = false;
            } else {
                self.rpm_value = next;
            }
        } else if self.rpm_value <= self.rpm_min.saturating_add(step) {
            self.rpm_value = self.rpm_min;
            self.sweep_direction_up = true;
        } else {
            self.rpm_value = self.rpm_value.saturating_sub(step);
        }
    }

    fn current_payload(&self) -> [u8; 8] {
        let rpm = self.rpm_value;
        let rpm_limiter = self.rpm_max.max(rpm);
        let mut data = [0u8; 8];

        data[0] = (rpm & 0xFF) as u8;
        data[1] = (rpm >> 8) as u8;
        data[2] = (rpm_limiter & 0xFF) as u8;
        data[3] = (rpm_limiter >> 8) as u8;
        data[4] = self.vehicle_light;
        data[5] = (self.battery_mv & 0xFF) as u8;
        data[6] = (self.battery_mv >> 8) as u8;
        data[7] = self.gear & 0x0F;

        data
    }

    fn send_vehicle_frame(&mut self) {
        let payload = self.current_payload();

        let send_result: Result<(), String> = (|| {
            let socket = self
                .socket
                .as_ref()
                .ok_or_else(|| "PCAN non connesso".to_owned())?;
            let frame = CanFrame::new(CAN_ID_VEHICLE_EXT, MessageType::Extended, &payload)
                .map_err(|err| format!("Frame CAN non valido: {err:?}"))?;
            socket
                .send(frame)
                .map_err(|err| format!("Errore invio CAN: {err}"))
        })();

        match send_result {
            Ok(()) => {
                self.last_payload = payload;
                self.sent_frames += 1;
                self.last_tx_time = Instant::now();
                self.set_info(format!("TX OK ({})", self.sent_frames));
            }
            Err(err) => self.set_error(err),
        }
    }
}

impl eframe::App for VcuSimulatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.normalize_limits();
        self.tick_sweep();

        if self.auto_transmit
            && self.socket.is_some()
            && self.last_tx_time.elapsed() >= Duration::from_millis(self.tx_period_ms)
        {
            self.send_vehicle_frame();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("VCU Simulator (PCAN)");
            ui.label("Messaggio Vehicle DBC: ID 0x700, Extended 29-bit, 8 byte");
            ui.separator();

            ui.group(|ui| {
                ui.heading("Connessione PCAN");
                egui::ComboBox::from_label("Canale")
                    .selected_text(self.selected_channel.label())
                    .show_ui(ui, |ui| {
                        for channel in UsbChannelChoice::ALL {
                            ui.selectable_value(
                                &mut self.selected_channel,
                                channel,
                                channel.label(),
                            );
                        }
                    });

                egui::ComboBox::from_label("Bitrate")
                    .selected_text(self.selected_baudrate.label())
                    .show_ui(ui, |ui| {
                        for bitrate in BaudrateChoice::ALL {
                            ui.selectable_value(
                                &mut self.selected_baudrate,
                                bitrate,
                                bitrate.label(),
                            );
                        }
                    });

                ui.horizontal(|ui| {
                    if self.socket.is_none() {
                        if ui.button("Connetti").clicked() {
                            self.connect();
                        }
                    } else if ui.button("Disconnetti").clicked() {
                        self.disconnect();
                    }

                    let status_color = if self.status_is_error {
                        egui::Color32::RED
                    } else if self.socket.is_some() {
                        egui::Color32::from_rgb(20, 180, 20)
                    } else {
                        egui::Color32::from_rgb(200, 150, 40)
                    };
                    ui.colored_label(status_color, &self.status_text);
                });
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.heading("RPM");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut self.rpm_min)
                            .range(0..=u16::MAX)
                            .speed(10.0)
                            .prefix("Min: "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut self.rpm_max)
                            .range(0..=u16::MAX)
                            .speed(10.0)
                            .prefix("Max: "),
                    );
                });

                ui.add(
                    egui::Slider::new(&mut self.rpm_value, self.rpm_min..=self.rpm_max).text("RPM"),
                );
                ui.label(format!("Valore attuale: {} rpm", self.rpm_value));

                ui.separator();
                ui.horizontal(|ui| {
                    if !self.sweep_active {
                        if ui.button("Avvia sweep").clicked() {
                            self.sweep_active = true;
                            self.last_sweep_step_time = Instant::now();
                        }
                    } else if ui.button("Ferma sweep").clicked() {
                        self.sweep_active = false;
                    }

                    if ui.button("Reset a min").clicked() {
                        self.reset_sweep_to_min();
                    }

                    ui.label(if self.sweep_direction_up {
                        "Direzione: salita"
                    } else {
                        "Direzione: discesa"
                    });
                });

                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut self.sweep_step_rpm)
                            .range(1..=5000)
                            .speed(5.0)
                            .prefix("Step RPM: "),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.sweep_period_ms, 10..=1000).text("Tick [ms]"),
                    );
                });
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.heading("Marcia");
                ui.horizontal(|ui| {
                    if ui.button("Giu").clicked() {
                        self.gear = self.gear.saturating_sub(1);
                    }
                    ui.label(format!("{} ({})", self.gear, gear_label(self.gear)));
                    if ui.button("Su").clicked() {
                        self.gear = (self.gear + 1).min(9);
                    }
                });
                ui.label("0 = N, 1..8 = marce avanti, 9 = R");
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.heading("Trasmissione");
                ui.checkbox(&mut self.auto_transmit, "Invio periodico abilitato");
                ui.add(egui::Slider::new(&mut self.tx_period_ms, 20..=1000).text("Periodo [ms]"));

                ui.horizontal(|ui| {
                    if ui.button("Invia adesso").clicked() {
                        self.send_vehicle_frame();
                    }
                    ui.label(format!("Frame inviati: {}", self.sent_frames));
                });
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.heading("Campi DBC aggiuntivi");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut self.battery_mv)
                            .range(0..=u16::MAX)
                            .speed(10.0)
                            .prefix("Battery[mV]: "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut self.vehicle_light)
                            .range(0..=u8::MAX)
                            .prefix("VehicleLight: "),
                    );
                });
                ui.label(format!(
                    "Payload attuale (0x700 ext): {}",
                    format_payload_hex(&self.current_payload())
                ));
            });
        });

        if (self.auto_transmit && self.socket.is_some()) || self.sweep_active {
            ctx.request_repaint_after(Duration::from_millis(5));
        }
    }
}

fn gear_label(gear: u8) -> &'static str {
    match gear {
        0 => "N",
        1 => "1",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        6 => "6",
        7 => "7",
        8 => "8",
        9 => "R",
        _ => "?",
    }
}

fn format_payload_hex(payload: &[u8; 8]) -> String {
    payload
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VCU Simulator")
            .with_inner_size([720.0, 680.0])
            .with_min_inner_size([640.0, 520.0]),
        ..Default::default()
    };

    if let Err(err) = eframe::run_native(
        "VCU Simulator",
        options,
        Box::new(|_cc| Ok(Box::<VcuSimulatorApp>::default())),
    ) {
        eprintln!("Errore avvio applicazione: {err}");
    }
}
