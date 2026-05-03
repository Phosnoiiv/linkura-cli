use crate::config::Global;
use anyhow::Result;
use clap::{Args as ClapArgs, Subcommand};
use linkura_api::ArchiveListOptions;

use linkura_i18n::t;

#[derive(Debug, Clone, ClapArgs)]
pub struct ArgsAPI {
    #[clap(short('o'), long = "output", value_name = "OUTPUT", help = t!("linkura.command.api.args.output.about").to_string())]
    pub output: Option<String>,
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    #[command(about = t!("linkura.command.api.subcommand.archive.about").to_string())]
    Archive(ArgsArchive),
    #[command(about = t!("linkura.command.api.subcommand.archive_details.about").to_string())]
    ArchiveDetails(ArgsArchiveDetails),
    #[command(about = t!("linkura.command.api.subcommand.archive_with_station.about").to_string())]
    ArchiveWithStation(ArgsArchiveWithStation),
    #[command(about = t!("linkura.command.api.subcommand.archive_with_station_details.about").to_string())]
    ArchiveWithStationDetails(ArgsArchiveWithStationDetails),
    #[command(about = t!("linkura.command.api.subcommand.grand_prix_ranking.about").to_string())]
    GrandPrixRanking(ArgsGrandPrixRanking),
}

#[derive(Debug, Clone, ClapArgs)]
pub struct ArgsArchive {
    #[clap(short('l'), long = "limit", value_name = "LIMIT", help = t!("linkura.command.api.subcommand.archive.args.limit.about").to_string())]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, ClapArgs)]
pub struct ArgsArchiveDetails {
    #[clap(short('i'), long = "id", value_name = "ID", help = t!("linkura.command.api.subcommand.archive_details.args.id.about").to_string())]
    pub id: String,
    #[clap(short('t'), long = "type", value_name = "LIVE TYPE", help = t!("linkura.command.api.subcommand.archive_details.args.type.about").to_string())]
    pub live_type: u8,
}

#[derive(Debug, Clone, ClapArgs)]
pub struct ArgsArchiveWithStation {
    #[clap(short('l'), long = "limit", value_name = "LIMIT", help = t!("linkura.command.api.subcommand.archive.args.limit.about").to_string())]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, ClapArgs)]
pub struct ArgsArchiveWithStationDetails {
    #[clap(short('i'), long = "id", value_name = "ID", help = t!("linkura.command.api.subcommand.archive_details.args.id.about").to_string())]
    pub id: String,
}

#[derive(Debug, Clone, ClapArgs)]
pub struct ArgsGrandPrixRanking {
    #[clap(short('i'), long = "id", value_name = "ID", help = t!("linkura.command.api.subcommand.grand_prix_ranking.args.id.about").to_string())]
    pub id: i32,
    #[clap(short('t'), long = "type", value_name = "RANKING TYPE", help = t!("linkura.command.api.subcommand.grand_prix_ranking.args.type.about").to_string())]
    pub ranking_type: i32,
}

pub async fn run(ctx: &Global, args: &ArgsAPI) -> Result<()> {
    let api_client = &ctx.api_client;
    let save_json = &args.output.clone().unwrap_or_default();
    match &args.command {
        Commands::Archive(archive_args) => {
            let archives = api_client
                .high_level()
                .get_archive_list(ArchiveListOptions {
                    limit: archive_args.limit,
                    ..Default::default()
                })
                .await?;
            if !save_json.is_empty() {
                std::fs::write(save_json, serde_json::to_string_pretty(&archives)?)?;
                tracing::info!("{}", t!("linkura.command.api.archive.saved", path = save_json));
            } else {
                tracing::info!(
                    "{}",
                    t!(
                        "linkura.command.api.archives.output",
                        json = serde_json::to_string_pretty(&archives)?
                    )
                );
            }
        }
        Commands::ArchiveDetails(details_args) => {
            let live_id = &details_args.id;
            let live_type = details_args.live_type;
            let details = api_client
                .high_level()
                .get_archive_details(live_id, live_type)
                .await?;
            if !save_json.is_empty() {
                std::fs::write(save_json, serde_json::to_string_pretty(&details)?)?;
                tracing::info!(
                    "{}",
                    t!("linkura.command.api.archive_details.saved", path = save_json)
                );
            } else {
                tracing::info!(
                    "{}",
                    t!(
                        "linkura.command.api.archive_details.output",
                        json = serde_json::to_string_pretty(&details)?
                    )
                );
            }
            //     tracing::info!("Archive details: {}", serde_json::to_string_pretty(&archive_details)?);
            // }
        }
        Commands::ArchiveWithStation(archive_with_station_args) => {
            let archives = api_client.raw().archive().get_with_station_list(&None).await?;
            if !save_json.is_empty() {
                std::fs::write(save_json, serde_json::to_string_pretty(&archives)?)?;
                tracing::info!("{}", t!("linkura.command.api.archive_with_station.saved", path = save_json));
            } else {
                tracing::info!(
                    "{}",
                    t!(
                        "linkura.command.api.archive_with_station.output",
                        json = serde_json::to_string_pretty(&archives)?
                    )
                );
            }
        }
        Commands::ArchiveWithStationDetails(details_args) => {
            let withstation_id = &details_args.id;
            let details = api_client.raw().archive().get_with_station_data(&linkura_api::model::GetWithStationDataRequest {
                withstation_id: Some(withstation_id.to_string()),
                extra: Default::default(),
            }).await?;
            if !save_json.is_empty() {
                std::fs::write(save_json, serde_json::to_string_pretty(&details)?)?;
                tracing::info!(
                    "{}",
                    t!("linkura.command.api.archive_with_station_details.saved", path = save_json)
                );
            } else {
                tracing::info!(
                    "{}",
                    t!(
                        "linkura.command.api.archive_with_station_details.output",
                        json = serde_json::to_string_pretty(&details)?
                    )
                );
            }
        }
        Commands::GrandPrixRanking(ranking_args) => {
            if save_json.is_empty() {
                anyhow::bail!("This command only supports output to a file. --output is required.");
            }
            let mut request = linkura_api::model::OutQuestLiveGrandPrixGetRankingListRequest {
                grand_prix_id: Some(ranking_args.id),
                ranking_type: Some(ranking_args.ranking_type),
                get_rank_type: Some(0),
                target_rank: Some(1),
                extra: Default::default(),
            };
            let first_page = api_client.raw().out_quest_live_grand_prix().get_ranking_list(&request).await?;
            let mut result = first_page.point_rankings.expect("Failed to fetch first page of the ranking");
            let lowest_rank = first_page.lowest_rank.unwrap_or(1000);
            tracing::info!("{}", t!("linkura.command.api.grand_prix_ranking.fetch.overview", count = lowest_rank));
            request.get_rank_type = Some(2);
            let mut current_rank = 27;
            while current_rank < lowest_rank {
                request.target_rank = Some(current_rank);
                let mut page = api_client.raw().out_quest_live_grand_prix().get_ranking_list(&request).await?;
                result.append(&mut page.point_rankings.expect(&t!("linkura.command.api.grand_prix_ranking.fetch.failed", rank_from = current_rank, rank_to = current_rank + 25)));
                tracing::info!("{}", t!("linkura.command.api.grand_prix_ranking.fetch.progress", rank_from = current_rank, rank_to = current_rank + 25));
                current_rank += 26;
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
            std::fs::write(save_json, serde_json::to_string_pretty(&result)?)?;
            tracing::info!("{}", t!("linkura.command.api.grand_prix_ranking.saved", path = save_json));
        }
    }
    Ok(())
}
