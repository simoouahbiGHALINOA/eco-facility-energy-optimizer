#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Load {
    pub id: String,
    pub watts: u32,
    pub priority: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Schedule {
    pub selected: Vec<String>,
    pub total_watts: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    InvalidLoad,
    DuplicateId,
}

pub fn plan(loads: &[Load], budget_watts: u32) -> Result<Schedule, PlanError> {
    let mut ordered = loads.to_vec();
    let mut ids = std::collections::BTreeSet::new();
    for load in &ordered {
        if load.id.trim().is_empty() || load.watts == 0 {
            return Err(PlanError::InvalidLoad);
        }
        if !ids.insert(load.id.as_str()) {
            return Err(PlanError::DuplicateId);
        }
    }
    ordered.sort_by(|left, right| {
        let left_density = u64::from(left.priority) * u64::from(right.watts);
        let right_density = u64::from(right.priority) * u64::from(left.watts);
        right_density
            .cmp(&left_density)
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut remaining = budget_watts;
    let mut schedule = Schedule {
        selected: Vec::new(),
        total_watts: 0,
    };
    for load in ordered {
        if load.watts <= remaining {
            remaining -= load.watts;
            schedule.total_watts += load.watts;
            schedule.selected.push(load.id);
        }
    }
    Ok(schedule)
}

#[cfg(test)]
mod tests {
    use super::{Load, PlanError, Schedule, plan};

    #[test]
    fn selects_loads_by_priority_density_within_budget() {
        let schedule = plan(
            &[
                Load {
                    id: "lighting".into(),
                    watts: 100,
                    priority: 10,
                },
                Load {
                    id: "hvac".into(),
                    watts: 500,
                    priority: 20,
                },
                Load {
                    id: "charging".into(),
                    watts: 300,
                    priority: 3,
                },
            ],
            600,
        )
        .expect("valid loads");
        assert_eq!(
            schedule,
            Schedule {
                selected: vec!["lighting".into(), "hvac".into()],
                total_watts: 600
            }
        );
    }

    #[test]
    fn rejects_duplicate_ids_and_zero_watt_loads() {
        let duplicate = Load {
            id: "same".into(),
            watts: 1,
            priority: 1,
        };
        assert_eq!(
            plan(&[duplicate.clone(), duplicate], 10),
            Err(PlanError::DuplicateId)
        );
        assert_eq!(
            plan(
                &[Load {
                    id: "zero".into(),
                    watts: 0,
                    priority: 1
                }],
                10
            ),
            Err(PlanError::InvalidLoad)
        );
    }
}
