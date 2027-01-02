use clap::{Parser, ValueEnum, error::ErrorKind};
use segzify::Converter;
use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
    process::ExitCode,
};

#[derive(Clone, ValueEnum)]
enum ReportFormat {
    /// 人が讀む形式で出力します。
    Text,
    /// JSON形式で出力します。
    Json,
    /// 變換情報を出力しません。
    None,
}
#[derive(Parser)]
#[command(
    name = "segzify",
    version,
    about = "日本語文を正字・正かなづかひへ變換します。"
)]
struct Args {
    /// 變換するUTF-8 text file。省略した時は標準入力から讀みます。
    input: Option<PathBuf>,

    /// 變換結果の出力先file。省略した時は標準出力へ書きます。--checkとは倂用できません。
    #[arg(short, long, conflicts_with = "check")]
    output: Option<PathBuf>,

    /// 變換情報の形式。
    /// --report-outputを指定し--reportを省略した時にはtext形式で出力します。
    #[arg(long, value_enum)]
    report: Option<ReportFormat>,

    /// 變換情報の出力先file。省略した時は標準error出力へ書きます。
    /// --reportを省略した時はtext形式で出力します。--report noneを指定してゐれば出力しません。
    #[arg(long)]
    report_output: Option<PathBuf>,

    /// 變換結果を出力せず、入力が既に正字・正かなづかひであるか檢査します。正字・正かなづかひでなければ終了statusを1とします。
    #[arg(long)]
    check: bool,

    /// 變換先が一つに定まらない字や、置換を見送った語句があれば終了statusを2とします。
    #[arg(long)]
    fail_on_unresolved: bool,
}
fn main() -> ExitCode {
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(error) => {
            let success = matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            );
            let _ = error.print();
            return ExitCode::from(if success { 0 } else { 64 });
        }
    };
    let input = match args.input {
        Some(path) => fs::read_to_string(path),
        None => {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).map(|_| s)
        }
    };
    let Ok(input) = input else {
        eprintln!("inputを讀み込めません");
        return ExitCode::from(66);
    };
    let Ok(converter) = Converter::embedded() else {
        eprintln!("變換dataを初期化できません");
        return ExitCode::from(70);
    };
    let (text, report) = converter.convert(&input);
    if !args.check && write_output(args.output.as_deref(), text.as_bytes(), false).is_err() {
        eprintln!("outputを書き込めません");
        return ExitCode::from(74);
    }
    let format = args.report.unwrap_or(if args.report_output.is_some() {
        ReportFormat::Text
    } else {
        ReportFormat::None
    });
    let rendered = match format {
        ReportFormat::Json => Some(serde_json::to_string_pretty(&report).unwrap() + "\n"),
        ReportFormat::Text => Some(format!("{report:#?}\n")),
        ReportFormat::None => None,
    };
    if let Some(rendered) = rendered
        && write_output(args.report_output.as_deref(), rendered.as_bytes(), true).is_err()
    {
        eprintln!("reportを書き込めません");
        return ExitCode::from(74);
    }
    let mut status = 0;
    if args.check && text != input {
        status |= 1;
    }
    if args.fail_on_unresolved
        && (!report.unresolved_ambiguous_characters.is_empty()
            || !report.boundary_skipped_compound_replacements.is_empty()
            || !report.unresolved_bunka_replacements.is_empty())
    {
        status |= 2;
    }
    ExitCode::from(status)
}

fn write_output(path: Option<&std::path::Path>, text: &[u8], stderr: bool) -> io::Result<()> {
    if let Some(path) = path {
        fs::write(path, text)
    } else if stderr {
        io::stderr().write_all(text)
    } else {
        io::stdout().write_all(text)
    }
}
