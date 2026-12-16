use crate::models::{
	ChartDetailRow, CourseDetailRow, CourseIndexRow, CourseRankingRow, CourseStageRow, PbDbRow,
};

#[derive(serde::Serialize)]
pub struct ChartLeaderboardJson {
	pub chart: ChartDetailRow,
	pub leaderboard: Vec<PbDbRow>,
	pub page: u32,
	pub total_pages: u32,
	pub total_rows: i64,
}

#[derive(serde::Serialize)]
pub struct CourseIndexJson<'a> {
	pub courses: Vec<&'a CourseIndexRow>,
}

#[derive(serde::Serialize)]
pub struct CourseLeaderboardJson {
	pub course: CourseDetailRow,
	pub stages: Vec<CourseStageRow>,
	pub leaderboard: Vec<CourseRankingRow>,
	pub page: u32,
	pub total_pages: u32,
	pub total_rows: i64,
}
