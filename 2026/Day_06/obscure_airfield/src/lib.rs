use glam::{DAffine2, DMat3, DVec2};
use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};

pub fn get_light_coordinates<T: BufRead + Seek>(
    input: &mut T,
    light_1_world_pos: (i64, i64),
    light_2_world_pos: (i64, i64),
    light_3_world_pos: (i64, i64),
    target_light_id: i32,
) -> (i64, i64) {
    input.seek(SeekFrom::Start(0)).unwrap();

    // 1. Build undirected adjacency map of all lights
    let mut lights: HashMap<i32, HashSet<i32>> = HashMap::new();

    for line in input.lines().map_while(Result::ok) {
        if let Some((left, right)) = line.trim().split_once('-') {
            if let Ok(light) = left.trim().parse::<i32>() {
                lights.entry(light).or_default();
                for orthogonally_adjacent_light in right
                    .split(',')
                    .filter_map(|value| value.trim().parse::<i32>().ok())
                {
                    lights
                        .entry(light)
                        .or_default()
                        .insert(orthogonally_adjacent_light);
                    lights
                        .entry(orthogonally_adjacent_light)
                        .or_default()
                        .insert(light);
                }
            }
        }
    }

    let corner_light = *lights
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .expect("No corner light found")
        .0;

    let (&first_adjacent_light, &second_adjacent_light) = lights[&corner_light]
        .iter()
        .collect_tuple()
        .expect("Corner light must have exactly two neighbors");

    let mut local_grid_positions: HashMap<i32, (i64, i64)> = HashMap::from([
        (corner_light, (0, 0)),
        (first_adjacent_light, (1, 0)),
        (second_adjacent_light, (0, 1)),
    ]);
    
    let mut occupied_grid_cells: HashSet<(i64, i64)> =
        HashSet::from([(0, 0), (1, 0), (0, 1)]);

    let mut pending_lights: VecDeque<i32> = lights.keys().copied().collect();
    let mut consecutive_stalls = 0;

    while let Some(current_light) = pending_lights.pop_front() {
        if local_grid_positions.contains_key(&current_light) {
            consecutive_stalls = 0;
            continue;
        }

        let placed_neighbor_positions: Vec<(i64, i64)> = lights[&current_light]
            .iter()
            .filter_map(|neighbor| local_grid_positions.get(neighbor).copied())
            .collect();

        let resolved_position = if placed_neighbor_positions.len() >= 2 {
            let (base_x, base_y) = placed_neighbor_positions[0];
            [
                (base_x + 1, base_y),
                (base_x - 1, base_y),
                (base_x, base_y + 1),
                (base_x, base_y - 1),
            ]
            .into_iter()
            .find(|&(candidate_x, candidate_y)| {
                !occupied_grid_cells.contains(&(candidate_x, candidate_y))
                    && placed_neighbor_positions
                        .iter()
                        .all(|&(neighbor_x, neighbor_y)| {
                            (candidate_x - neighbor_x).abs() + (candidate_y - neighbor_y).abs() == 1
                        })
            })
        } else if placed_neighbor_positions.len() == 1 && lights[&current_light].len() <= 3 {
            let (neighbor_x, neighbor_y) = placed_neighbor_positions[0];
            [
                (neighbor_x + 1, neighbor_y),
                (neighbor_x - 1, neighbor_y),
                (neighbor_x, neighbor_y + 1),
                (neighbor_x, neighbor_y - 1),
            ]
            .into_iter()
            .filter(|cell| !occupied_grid_cells.contains(cell) && cell.0 >= 0 && cell.1 >= 0)
            .exactly_one()
            .ok()
        } else {
            None
        };

        if let Some(position) = resolved_position {
            local_grid_positions.insert(current_light, position);
            occupied_grid_cells.insert(position);
            consecutive_stalls = 0;
        } else {
            consecutive_stalls += 1;
            assert!(
                consecutive_stalls <= pending_lights.len() + 1,
                "Grid reconstruction stalled at light {}",
                current_light
            );
            pending_lights.push_back(current_light);
        }
    }

    let build_local_column = |light_id: i32| {
        let (local_x, local_y) = local_grid_positions[&light_id];
        DVec2::new(local_x as f64, local_y as f64).extend(1.0)
    };
    let build_world_column = |(world_x, world_y): (i64, i64)| {
        DVec2::new(world_x as f64, world_y as f64).extend(1.0)
    };

    let local_anchor_matrix = DMat3::from_cols(
        build_local_column(1),
        build_local_column(2),
        build_local_column(3),
    );
    let world_anchor_matrix = DMat3::from_cols(
        build_world_column(light_1_world_pos),
        build_world_column(light_2_world_pos),
        build_world_column(light_3_world_pos),
    );

    let grid_to_world_transform =
        DAffine2::from_mat3(world_anchor_matrix * local_anchor_matrix.inverse());

    let (target_local_x, target_local_y) = local_grid_positions[&target_light_id];
    let target_world_point = grid_to_world_transform
        .transform_point2(DVec2::new(target_local_x as f64, target_local_y as f64));

    (
        target_world_point.x.round() as i64,
        target_world_point.y.round() as i64,
    )
}


pub fn get_center_light<T: BufRead + Seek>(input: &mut T) -> i32 {
    input.seek(SeekFrom::Start(0)).unwrap();
    let mut lights: HashMap<i32, HashSet<i32>> = HashMap::new();

    for line in input.lines().map_while(Result::ok) {
        if let Some((left, right)) = line.trim().split_once('-') {
            if let Ok(light) = left.trim().parse::<i32>() {
                lights.entry(light).or_default();
                for orthogonally_adjacent_light in right.split(',').filter_map(|value| value.trim().parse::<i32>().ok()) {
                    lights.entry(light).or_default().insert(orthogonally_adjacent_light);
                    lights.entry(orthogonally_adjacent_light).or_default().insert(light);
                }
            }
        }
    }

    lights.keys()
        .copied()
        .min_by_key(|&start| {
            let mut dist = HashMap::new();
            let mut queue = VecDeque::new();
            dist.insert(start, 0usize);
            queue.push_back(start);

            while let Some(light) = queue.pop_front() {
                let d = dist[&light];
                for &orthogonally_adjacent_light in &lights[&light] {
                    if !dist.contains_key(&orthogonally_adjacent_light) {
                        dist.insert(orthogonally_adjacent_light, d + 1);
                        queue.push_back(orthogonally_adjacent_light);
                    }
                }
            }

            let total_distance: usize = dist.values().sum();
            (total_distance, start)
        })
        .expect("Graph is empty")
}