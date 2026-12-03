use eframe::egui;
use std::process::Command;
use std::path::PathBuf;
use std::fs;

struct TeamsLauncher {
    username: String,
    selected_version: String,
    versions: Vec<String>,
    ram_mb: u32,
    status: String,
    minecraft_path: PathBuf,
    server_ip: String,
}

impl Default for TeamsLauncher {
    fn default() -> Self {
        let mc_path = dirs::home_dir().unwrap_or_default().join(".minecraft");
        Self {
            username: "Player".to_string(),
            selected_version: "1.20.1".to_string(),
            versions: vec!["1.20.1".to_string(),"1.19.4".to_string(),"1.18.2".to_string(),"1.16.5".to_string(),"1.8.9".to_string()],
            ram_mb: 2048,
            status: "مرحبا بيك في Teams Launcher!".to_string(),
            minecraft_path: mc_path,
            server_ip: "play.teams.gg".to_string(),
        }
    }
}

impl TeamsLauncher {
    fn launch_game(&mut self) {
        if self.username.trim().is_empty() {
            self.status = "كتب السمية ديالك بعدا!".to_string();
            return;
        }
        self.status = format!("كيطلق ماينكرافت {}...", self.selected_version);
        let jar_path = self.minecraft_path.join("versions").join(&self.selected_version).join(format!("{}.jar", self.selected_version));
        if !jar_path.exists() {
            self.status = format!("مالقيتش النسخة {}", self.selected_version);
            return;
        }
        let result = Command::new("java")
            .arg(format!("-Xmx{}M", self.ram_mb))
