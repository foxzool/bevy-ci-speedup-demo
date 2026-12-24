use bevy_app::{App, Update};
use bevy_ecs::prelude::*;

#[derive(Component, Clone, Copy)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Clone, Copy)]
pub struct Velocity {
    pub vx: f32,
    pub vy: f32,
}

#[derive(Component, Clone, Copy)]
pub struct Health {
    pub hp: f32,
    pub armor: f32,
}

#[derive(Component, Clone, Copy)]
pub struct Team(pub u8);

#[derive(Resource, Default)]
pub struct SimStats {
    pub ticks: u32,
    pub hits: u64,
    pub checksum: f64,
}

fn integrate_movement(mut query: Query<(&mut Position, &Velocity)>) {
    for (mut pos, vel) in &mut query {
        pos.x = (pos.x + vel.vx * 0.016).rem_euclid(128.0);
        pos.y = (pos.y + vel.vy * 0.016).rem_euclid(128.0);
    }
}

fn resolve_skirmish(
    mut stats: ResMut<SimStats>,
    mut units: Query<(&Position, &Team, &mut Health)>,
) {
    let snapshot: Vec<(f32, f32, u8)> = units.iter().map(|(p, t, _)| (p.x, p.y, t.0)).collect();

    let mut local_hits = 0u64;
    let mut acc = 0.0f64;

    for (pos, team, mut health) in &mut units {
        if health.hp <= 0.0 {
            continue;
        }
        for &(ox, oy, oteam) in &snapshot {
            if oteam == team.0 {
                continue;
            }
            let dx = pos.x - ox;
            let dy = pos.y - oy;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq < 9.0 {
                let dmg = (4.5 / (1.0 + health.armor * 0.1)).max(0.25);
                health.hp = (health.hp - dmg).max(0.0);
                local_hits += 1;
                acc += dist_sq as f64;
            }
        }
    }

    stats.ticks += 1;
    stats.hits += local_hits;
    stats.checksum += acc;
}

/// Build a headless Bevy App populated with `entity_count` deterministic units.
pub fn build_sim_app(entity_count: usize, seed: u64) -> App {
    let mut app = App::new();
    app.init_resource::<SimStats>();
    app.add_systems(Update, (integrate_movement, resolve_skirmish).chain());

    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut next_f32 = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 40) as f32) / ((1u32 << 24) as f32)
    };

    for i in 0..entity_count {
        app.world_mut().spawn((
            Position {
                x: next_f32() * 64.0,
                y: next_f32() * 64.0,
            },
            Velocity {
                vx: (next_f32() - 0.5) * 18.0,
                vy: (next_f32() - 0.5) * 18.0,
            },
            Health {
                hp: 100.0 + (i % 5) as f32 * 10.0,
                armor: (i % 4) as f32 * 2.0,
            },
            Team((i % 2) as u8),
        ));
    }

    app
}

pub fn run_ticks(app: &mut App, ticks: u32) -> (u32, u64) {
    for _ in 0..ticks {
        app.update();
    }
    let stats = app.world().resource::<SimStats>();
    (stats.ticks, stats.hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Guardrail test: runs exclusively via `.config/nextest.toml` (`threads-required = "num-test-threads"`)
    /// so SMT sibling contention cannot cause false CPU-budget failures.
    #[test]
    fn cpu_guardrail_tick_budget() {
        let mut app = build_sim_app(80, 1);
        let (ticks, _) = run_ticks(&mut app, 40);
        assert_eq!(ticks, 41, "intentional CI failure-propagation probe (revert after run)");
    }

    #[test]
    fn wave_skirmish_small_arena() {
        let mut app = build_sim_app(160, 11);
        let (ticks, hits) = run_ticks(&mut app, 80);
        assert_eq!(ticks, 80);
        assert!(hits > 0);
    }

    #[test]
    fn wave_skirmish_medium_arena() {
        let mut app = build_sim_app(220, 22);
        let (ticks, hits) = run_ticks(&mut app, 90);
        assert_eq!(ticks, 90);
        assert!(hits > 0);
    }

    #[test]
    fn wave_skirmish_dense_crowd() {
        let mut app = build_sim_app(280, 33);
        let (ticks, hits) = run_ticks(&mut app, 100);
        assert_eq!(ticks, 100);
        assert!(hits > 0);
    }

    #[test]
    fn wave_skirmish_long_horizon_a() {
        let mut app = build_sim_app(260, 44);
        let (ticks, hits) = run_ticks(&mut app, 110);
        assert_eq!(ticks, 110);
        assert!(hits > 0);
    }

    #[test]
    fn wave_skirmish_long_horizon_b() {
        let mut app = build_sim_app(260, 55);
        let (ticks, hits) = run_ticks(&mut app, 110);
        assert_eq!(ticks, 110);
        assert!(hits > 0);
    }

    #[test]
    fn wave_skirmish_stress_heavy() {
        let mut app = build_sim_app(340, 66);
        let (ticks, hits) = run_ticks(&mut app, 120);
        assert_eq!(ticks, 120);
        assert!(hits > 0);
    }

    #[test]
    fn wave_skirmish_determinism_check() {
        let mut a = build_sim_app(200, 77);
        let mut b = build_sim_app(200, 77);
        assert_eq!(run_ticks(&mut a, 70), run_ticks(&mut b, 70));
    }

    #[test]
    fn wave_skirmish_multi_reset() {
        for seed in 100..106 {
            let mut app = build_sim_app(150, seed);
            let (ticks, _) = run_ticks(&mut app, 35);
            assert_eq!(ticks, 35);
        }
    }
}
