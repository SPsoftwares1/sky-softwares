use serde::Serialize;
use std::{collections::BTreeMap, env, process::ExitCode};

const WEEKS_PER_MONTH: f64 = 52.0 / 12.0;

#[derive(Debug, Clone, PartialEq)]
struct Inputs {
    technicians: u32,
    incidents_per_technician_week: f64,
    minutes_saved_per_incident: f64,
    loaded_hourly_cost_usd: f64,
    monthly_service_fee_usd: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct Estimate {
    estimate_type: &'static str,
    technicians: u32,
    incidents_per_technician_week: f64,
    measured_minutes_saved_per_incident: f64,
    loaded_hourly_cost_usd: f64,
    monthly_service_fee_usd: f64,
    modeled_monthly_hours_recovered: f64,
    modeled_gross_monthly_value_usd: f64,
    modeled_net_monthly_value_usd: f64,
}

impl Inputs {
    fn validate(&self) -> Result<(), String> {
        if self.technicians == 0 {
            return Err("--technicians must be greater than zero".into());
        }
        for (name, value) in [
            (
                "--incidents-per-technician-week",
                self.incidents_per_technician_week,
            ),
            (
                "--minutes-saved-per-incident",
                self.minutes_saved_per_incident,
            ),
            ("--loaded-hourly-cost-usd", self.loaded_hourly_cost_usd),
            ("--monthly-service-fee-usd", self.monthly_service_fee_usd),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("{name} must be a finite, non-negative number"));
            }
        }
        if self.incidents_per_technician_week == 0.0 {
            return Err("--incidents-per-technician-week must be greater than zero".into());
        }
        if self.minutes_saved_per_incident == 0.0 {
            return Err("--minutes-saved-per-incident must be greater than zero".into());
        }
        if self.loaded_hourly_cost_usd == 0.0 {
            return Err("--loaded-hourly-cost-usd must be greater than zero".into());
        }
        Ok(())
    }

    fn estimate(&self) -> Result<Estimate, String> {
        self.validate()?;
        let monthly_hours = f64::from(self.technicians)
            * self.incidents_per_technician_week
            * (self.minutes_saved_per_incident / 60.0)
            * WEEKS_PER_MONTH;
        let gross = monthly_hours * self.loaded_hourly_cost_usd;
        let net = gross - self.monthly_service_fee_usd;
        if !monthly_hours.is_finite() || !gross.is_finite() || !net.is_finite() {
            return Err("inputs exceed the supported numeric range".into());
        }
        Ok(Estimate {
            estimate_type: "modeled_from_customer_measured_inputs_not_a_savings_guarantee",
            technicians: self.technicians,
            incidents_per_technician_week: self.incidents_per_technician_week,
            measured_minutes_saved_per_incident: self.minutes_saved_per_incident,
            loaded_hourly_cost_usd: self.loaded_hourly_cost_usd,
            monthly_service_fee_usd: self.monthly_service_fee_usd,
            modeled_monthly_hours_recovered: monthly_hours,
            modeled_gross_monthly_value_usd: gross,
            modeled_net_monthly_value_usd: net,
        })
    }
}

fn parse_inputs(args: &[String]) -> Result<Inputs, String> {
    let mut values = BTreeMap::new();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let Some(name) = flag.strip_prefix("--") else {
            return Err(format!("unexpected argument: {flag}"));
        };
        if name.is_empty() {
            return Err("empty option name".into());
        }
        if ![
            "technicians",
            "incidents-per-technician-week",
            "minutes-saved-per-incident",
            "loaded-hourly-cost-usd",
            "monthly-service-fee-usd",
        ]
        .contains(&name)
        {
            return Err(format!("unknown option: {flag}"));
        }
        let value = iter
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        if values.insert(name, value.as_str()).is_some() {
            return Err(format!("duplicate option: {flag}"));
        }
    }

    let required = |name: &str| {
        values
            .get(name)
            .copied()
            .ok_or_else(|| format!("missing required option: --{name}"))
    };
    let technicians = required("technicians")?
        .parse::<u32>()
        .map_err(|_| "--technicians must be an unsigned integer".to_string())?;
    let parse_number = |name: &str| -> Result<f64, String> {
        required(name)?
            .parse::<f64>()
            .map_err(|_| format!("--{name} must be a number"))
    };

    let inputs = Inputs {
        technicians,
        incidents_per_technician_week: parse_number("incidents-per-technician-week")?,
        minutes_saved_per_incident: parse_number("minutes-saved-per-incident")?,
        loaded_hourly_cost_usd: parse_number("loaded-hourly-cost-usd")?,
        monthly_service_fee_usd: parse_number("monthly-service-fee-usd")?,
    };
    inputs.validate()?;
    Ok(inputs)
}

fn usage() {
    println!(
        "DK-SUPPORTCRYPT pilot ROI estimator\n\
         Usage:\n\
           dk-supportcrypt-roi --technicians N --incidents-per-technician-week N \\\n\
             --minutes-saved-per-incident N --loaded-hourly-cost-usd N \\\n\
             --monthly-service-fee-usd N\n\n\
         Use observed pilot measurements, not assumed product savings.\n\
         The estimate is a scenario model, not a guarantee."
    );
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        usage();
        return Ok(());
    }
    let estimate = parse_inputs(args)?.estimate()?;
    let output = serde_json::to_string_pretty(&estimate).map_err(|error| error.to_string())?;
    println!("{output}");
    Ok(())
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("dk-supportcrypt-roi: {error}");
            usage();
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Inputs {
        Inputs {
            technicians: 4,
            incidents_per_technician_week: 10.0,
            minutes_saved_per_incident: 6.0,
            loaded_hourly_cost_usd: 45.0,
            monthly_service_fee_usd: 299.0,
        }
    }

    #[test]
    fn calculates_monthly_value_from_observed_pilot_inputs() {
        let estimate = example().estimate().expect("valid estimate");
        assert!((estimate.modeled_monthly_hours_recovered - (208.0 / 12.0)).abs() < 1e-10);
        assert!((estimate.modeled_gross_monthly_value_usd - 780.0).abs() < 1e-10);
        assert!((estimate.modeled_net_monthly_value_usd - 481.0).abs() < 1e-10);
    }

    #[test]
    fn rejects_zero_technicians_and_zero_measurements() {
        let mut inputs = example();
        inputs.technicians = 0;
        assert!(inputs.validate().is_err());
        inputs = example();
        inputs.minutes_saved_per_incident = 0.0;
        assert!(inputs.validate().is_err());
    }

    #[test]
    fn rejects_non_finite_and_negative_cost_inputs() {
        let mut inputs = example();
        inputs.loaded_hourly_cost_usd = f64::NAN;
        assert!(inputs.validate().is_err());
        inputs = example();
        inputs.monthly_service_fee_usd = -1.0;
        assert!(inputs.validate().is_err());
    }

    #[test]
    fn rejects_duplicate_and_missing_cli_options() {
        let duplicate = vec![
            "--technicians".into(),
            "2".into(),
            "--technicians".into(),
            "3".into(),
        ];
        assert!(parse_inputs(&duplicate)
            .unwrap_err()
            .contains("duplicate option"));
        assert!(parse_inputs(&[])
            .unwrap_err()
            .contains("missing required option"));
    }

    #[test]
    fn rejects_unknown_options() {
        let args = vec!["--surprise".into(), "1".into()];
        assert!(parse_inputs(&args).unwrap_err().contains("unknown option"));
    }
}
