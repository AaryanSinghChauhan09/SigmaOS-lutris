#![forbid(unsafe_code)]
//! SigmaOS Lutris integration: manage game runners and library.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LutrisError {
    #[error("game not found: {0}")]
    GameNotFound(String),
    #[error("runner not supported: {0}")]
    RunnerNotSupported(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Runner {
    Wine,
    Steam,
    Native,
    DOSBox,
}

impl Runner {
    pub fn as_str(&self) -> &'static str {
        match self {
            Runner::Wine => "wine",
            Runner::Steam => "steam",
            Runner::Native => "native",
            Runner::DOSBox => "dosbox",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LutrisGame {
    pub slug: String,
    pub name: String,
    pub runner: Runner,
    pub install_dir: String,
    pub playtime_minutes: u64,
}

impl LutrisGame {
    pub fn new(slug: &str, name: &str, runner: Runner, install_dir: &str) -> Self {
        Self {
            slug: slug.to_string(),
            name: name.to_string(),
            runner,
            install_dir: install_dir.to_string(),
            playtime_minutes: 0,
        }
    }

    pub fn add_playtime(&mut self, minutes: u64) {
        self.playtime_minutes += minutes;
    }
}

pub struct LutrisManager {
    games: Vec<LutrisGame>,
}

impl LutrisManager {
    pub fn new() -> Self {
        Self { games: Vec::new() }
    }

    pub fn add_game(&mut self, g: LutrisGame) {
        self.games.push(g);
    }

    pub fn get_game(&self, slug: &str) -> Result<&LutrisGame, LutrisError> {
        self.games
            .iter()
            .find(|g| g.slug == slug)
            .ok_or_else(|| LutrisError::GameNotFound(slug.to_string()))
    }

    pub fn list_games(&self) -> &[LutrisGame] {
        &self.games
    }

    pub fn remove_game(&mut self, slug: &str) -> Result<(), LutrisError> {
        let pos = self
            .games
            .iter()
            .position(|g| g.slug == slug)
            .ok_or_else(|| LutrisError::GameNotFound(slug.to_string()))?;
        self.games.remove(pos);
        Ok(())
    }
}

impl Default for LutrisManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_game_aaa() {
        // Arrange
        let mut mgr = LutrisManager::new();
        let g = LutrisGame::new("witcher3", "The Witcher 3", Runner::Wine, "/games/witcher3");
        // Act
        mgr.add_game(g);
        let retrieved = mgr.get_game("witcher3").unwrap();
        // Assert
        assert_eq!(retrieved.name, "The Witcher 3");
        assert_eq!(retrieved.runner, Runner::Wine);
    }

    #[test]
    fn test_playtime_tracking_aaa() {
        // Arrange
        let mut g = LutrisGame::new("hl2", "Half-Life 2", Runner::Steam, "/games/hl2");
        // Act
        g.add_playtime(120);
        g.add_playtime(45);
        // Assert
        assert_eq!(g.playtime_minutes, 165);
    }

    #[test]
    fn test_remove_game_aaa() {
        // Arrange
        let mut mgr = LutrisManager::new();
        mgr.add_game(LutrisGame::new(
            "doom",
            "DOOM",
            Runner::Native,
            "/games/doom",
        ));
        // Act
        mgr.remove_game("doom").unwrap();
        // Assert
        assert!(mgr.list_games().is_empty());
    }

    #[test]
    fn test_game_not_found_aaa() {
        // Arrange
        let mgr = LutrisManager::new();
        // Act
        let result = mgr.get_game("nonexistent");
        // Assert
        assert!(matches!(result, Err(LutrisError::GameNotFound(_))));
    }

    #[test]
    fn test_runner_as_str_values_aaa() {
        // Arrange / Assert
        assert_eq!(Runner::Wine.as_str(), "wine");
        assert_eq!(Runner::Steam.as_str(), "steam");
        assert_eq!(Runner::Native.as_str(), "native");
        assert_eq!(Runner::DOSBox.as_str(), "dosbox");
    }

    #[test]
    fn test_playtime_accumulates_aaa() {
        // Arrange
        let mut g = LutrisGame::new("game", "Game", Runner::Wine, "/games/game");
        // Act
        g.add_playtime(30);
        g.add_playtime(45);
        // Assert
        assert_eq!(g.playtime_minutes, 75);
    }

    #[test]
    fn test_remove_game_then_not_found_aaa() {
        // Arrange
        let mut mgr = LutrisManager::new();
        mgr.add_game(LutrisGame::new("g1", "Game One", Runner::Native, "/g1"));
        // Act
        mgr.remove_game("g1").unwrap();
        // Assert
        assert!(mgr.list_games().is_empty());
        assert!(matches!(
            mgr.remove_game("g1"),
            Err(LutrisError::GameNotFound(_))
        ));
    }

    #[test]
    fn test_game_initial_playtime_zero_aaa() {
        // Arrange / Act
        let g = LutrisGame::new("g", "G", Runner::DOSBox, "/g");
        // Assert
        assert_eq!(g.playtime_minutes, 0);
        assert_eq!(g.install_dir, "/g");
    }

    #[test]
    fn test_get_game_not_found_aaa() {
        // Arrange
        let mgr = LutrisManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_game("missing"),
            Err(LutrisError::GameNotFound(_))
        ));
    }
}
