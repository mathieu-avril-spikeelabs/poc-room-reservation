//! Salles prédéfinies, fournies au démarrage (FR-001, research.md R10).

use crate::domain::Room;

/// Liste en dur des salles : Atlas (8) et Borée (4).
pub fn default_rooms() -> Vec<Room> {
    vec![
        Room {
            name: "Atlas".to_string(),
            capacity: 8,
        },
        Room {
            name: "Borée".to_string(),
            capacity: 4,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FR-001 : noms uniques, capacités strictement positives, Atlas (8) présente.
    #[test]
    fn salles_predefinies_valides() {
        let salles = default_rooms();

        let mut noms: Vec<&str> = salles.iter().map(|s| s.name.as_str()).collect();
        noms.sort_unstable();
        noms.dedup();
        assert_eq!(
            noms.len(),
            salles.len(),
            "les noms de salles doivent être uniques"
        );

        assert!(
            salles.iter().all(|s| s.capacity > 0),
            "chaque capacité doit être strictement positive"
        );

        let atlas = salles.iter().find(|s| s.name == "Atlas");
        assert_eq!(
            atlas.map(|s| s.capacity),
            Some(8),
            "Atlas doit avoir une capacité de 8"
        );
    }
}
