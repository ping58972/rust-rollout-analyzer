use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, error::Error, io::Read};

pub type AnalysisResult<T> = Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
struct Sample {
    episode: String,
    time_s: f64,
    stood: bool,
    joint: String,
    torque_nm: f64,
    limit_nm: f64,
}

#[derive(Default)]
struct Episode {
    last: Option<f64>,
    first: f64,
    stood_at: Option<f64>,
    joints: BTreeMap<String, Joint>,
}

#[derive(Default, Serialize)]
pub struct Joint {
    pub samples: u64,
    pub at_limit: u64,
    pub failed_samples: u64,
    pub failed_at_limit: u64,
}

#[derive(Serialize)]
pub struct Report {
    pub episodes: usize,
    pub successes: usize,
    pub success_rate: f64,
    pub mean_seconds_to_stand: Option<f64>,
    pub joints: BTreeMap<String, Joint>,
}

pub fn analyze(reader: impl Read) -> AnalysisResult<Report> {
    let mut csv = csv::Reader::from_reader(reader);
    let mut episodes = BTreeMap::<String, Episode>::new();
    for (index, row) in csv.deserialize::<Sample>().enumerate() {
        let line = index + 2;
        let sample = row?;
        if sample.episode.trim().is_empty()
            || sample.joint.trim().is_empty()
            || !sample.time_s.is_finite()
            || sample.time_s < 0.0
            || !sample.torque_nm.is_finite()
            || !sample.limit_nm.is_finite()
            || sample.limit_nm <= 0.0
        {
            return Err(
                format!("record {line}: invalid identifier, timestamp, torque, or limit").into(),
            );
        }
        let episode = episodes.entry(sample.episode).or_default();
        if episode.last.is_none() {
            episode.first = sample.time_s;
        }
        if episode.last.is_some_and(|last| sample.time_s < last) {
            return Err(format!("record {line}: episode timestamps must be nondecreasing").into());
        }
        episode.last = Some(sample.time_s);
        if sample.stood {
            episode
                .stood_at
                .get_or_insert(sample.time_s - episode.first);
        }
        let joint = episode.joints.entry(sample.joint).or_default();
        joint.samples += 1;
        joint.at_limit += u64::from(sample.torque_nm.abs() >= sample.limit_nm);
    }
    if episodes.is_empty() {
        return Err("input contains no samples".into());
    }
    let mut report = Report {
        episodes: episodes.len(),
        successes: 0,
        success_rate: 0.0,
        mean_seconds_to_stand: None,
        joints: BTreeMap::new(),
    };
    let mut standing_time = 0.0;
    for episode in episodes.into_values() {
        if let Some(seconds) = episode.stood_at {
            report.successes += 1;
            // Incremental mean avoids overflow from summing long durations.
            standing_time += (seconds - standing_time) / report.successes as f64;
        }
        for (name, reading) in episode.joints {
            let totals = report.joints.entry(name).or_default();
            totals.samples += reading.samples;
            totals.at_limit += reading.at_limit;
            if episode.stood_at.is_none() {
                totals.failed_samples += reading.samples;
                totals.failed_at_limit += reading.at_limit;
            }
        }
    }
    report.success_rate = report.successes as f64 / report.episodes as f64;
    report.mean_seconds_to_stand = (report.successes > 0).then_some(standing_time);
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_interleaved_episodes_and_signed_torque() {
        let report = analyze(include_bytes!("../fixtures/low.csv").as_slice()).unwrap();
        assert_eq!((report.episodes, report.successes), (3, 1));
        assert_eq!(report.mean_seconds_to_stand, Some(2.0));
        assert_eq!(report.joints["knee"].failed_at_limit, 4);
    }

    #[test]
    fn invalid_input_is_rejected() {
        let header = "episode,time_s,stood,joint,torque_nm,limit_nm\n";
        for rows in [
            "",
            "a,0,false,k,NaN,1",
            "a,0,false,k,1,0",
            "a,1,false,k,0,1\na,0,false,k,0,1",
            "a,0,false,k,,1",
        ] {
            assert!(
                analyze(format!("{header}{rows}").as_bytes()).is_err(),
                "{rows}"
            );
        }
    }

    #[test]
    fn no_standing_observation_yields_no_duration() {
        let input = b"episode,time_s,stood,joint,torque_nm,limit_nm\na,1,false,k,0,1\n";
        assert_eq!(analyze(&input[..]).unwrap().mean_seconds_to_stand, None);
    }
}
