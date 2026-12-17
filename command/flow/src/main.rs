mod commit;
mod excerpt;
mod git;
mod log;
mod mise;
mod verify;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// git と PR の定型操作を 1 回で済ませ、結果を短く返す
#[derive(Parser)]
#[command(name = "flow")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Commit(CommitArgs),
}

/// 検証してから、指定したファイルだけをコミットする
///
/// 検証が落ちたらコミットせず、原因の箇所と全文ログのパスを返す。
/// --verify を省くと ~/.config/flow/<repo>.verify（1 行 1 コマンド）、無ければ mise の verify タスクを流す。
/// どちらも無ければ検証せずにコミットし、結果に「検証なし」と出す。
#[derive(clap::Args)]
#[command(verbatim_doc_comment)]
pub struct CommitArgs {
    /// 対象のディレクトリ。ファイルのパスもここからの相対で書く
    #[arg(short = 'C', default_value = ".", value_name = "DIR")]
    dir: PathBuf,

    /// コミットメッセージ。2 つ目以降は段落として本文に入る
    #[arg(short, long = "message", required = true)]
    message: Vec<String>,

    /// コミット前に流す mise タスク（複数回指定できる）。検証のタスクだけを受け付ける
    #[arg(long, value_name = "TASK")]
    verify: Vec<String>,

    /// コミットするファイル。ほかにステージ済みのものがあっても含めない
    #[arg(required = true)]
    files: Vec<String>,
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Commit(args) => commit::run(&args),
    };

    match result {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}
