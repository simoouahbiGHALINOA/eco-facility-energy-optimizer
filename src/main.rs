use eco_facility_energy_optimizer::{Load, plan};

fn main() {
    let loads = [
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
    ];
    match plan(&loads, 600) {
        Ok(schedule) => println!(
            "selected={:?} load={}W",
            schedule.selected, schedule.total_watts
        ),
        Err(error) => {
            eprintln!("planning failed: {error:?}");
            std::process::exit(1);
        }
    }
}
