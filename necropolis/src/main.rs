mod ledger;
mod omen;

use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Backend {
    Ollama,
    OpenAiCompatible,
    DeepSeek,
}

impl Backend {
    fn label(self) -> &'static str {
        match self {
            Self::Ollama => "Ollama",
            Self::OpenAiCompatible => "OpenAI-compatible local server",
            Self::DeepSeek => "DeepSeek cloud API",
        }
    }
}

#[derive(Debug, Clone)]
struct Inference {
    backend: Backend,
    base_url: String,
    client: Client,
}

#[derive(Debug, Deserialize)]
struct OllamaTags {
    models: Vec<OllamaModel>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
}

#[derive(Debug, Deserialize)]
struct OpenAiModels {
    data: Vec<OpenAiModel>,
}

#[derive(Debug, Deserialize)]
struct OpenAiModel {
    id: String,
}

#[derive(Debug, Serialize)]
struct OllamaGenerate<'a> {
    model: &'a str,
    prompt: &'a str,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: [ChatMessage<'a>; 1],
    stream: bool,
}

#[derive(Debug, Serialize)]
struct ChatMessage<'a> {
    role: &'static str,
    content: &'a str,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessageOwned,
}

#[derive(Debug, Deserialize)]
struct ChatMessageOwned {
    content: String,
}

impl Inference {
    fn detect() -> Option<Self> {
        let probe_client = Client::builder()
            .timeout(Duration::from_secs(2))
            .build()
            .ok()?;
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .ok()?;

        let force_deepseek = env::var("DK_PROVIDER")
            .is_ok_and(|provider| provider.eq_ignore_ascii_case("deepseek"));

        let ollama_url = env::var("DK_OLLAMA_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:11434".to_owned())
            .trim_end_matches('/')
            .to_owned();
        if !force_deepseek && probe_client.get(format!("{ollama_url}/api/tags")).send().is_ok() {
            return Some(Self {
                backend: Backend::Ollama,
                base_url: ollama_url,
                client,
            });
        }

        let openai_url = env::var("DK_OPENAI_BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8080/v1".to_owned())
            .trim_end_matches('/')
            .to_owned();
        if !force_deepseek && probe_client.get(format!("{openai_url}/models")).send().is_ok() {
            return Some(Self {
                backend: Backend::OpenAiCompatible,
                base_url: openai_url,
                client,
            });
        }

        let api_key = env::var("DK_DEEPSEEK_API_KEY").ok();
        if remote_access_enabled(env::var("DK_ALLOW_REMOTE").ok().as_deref(), api_key.as_deref()) {
            let base_url = "https://api.deepseek.com".to_owned();
            if probe_client
                .get(format!("{base_url}/models"))
                .bearer_auth(api_key.as_deref().unwrap_or_default())
                .send()
                .is_ok_and(|response| response.status().is_success())
            {
                return Some(Self { backend: Backend::DeepSeek, base_url, client });
            }
        }
        None
    }

    fn models(&self) -> Result<Vec<String>, String> {
        let url = match self.backend {
            Backend::Ollama => format!("{}/api/tags", self.base_url),
            Backend::OpenAiCompatible | Backend::DeepSeek => format!("{}/models", self.base_url),
        };
        let mut request = self.client.get(url);
        if self.backend == Backend::DeepSeek {
            let token = env::var("DK_DEEPSEEK_API_KEY")
                .map_err(|_| "DK_DEEPSEEK_API_KEY is required for DeepSeek model discovery".to_owned())?;
            request = request.bearer_auth(token);
        } else if self.backend == Backend::OpenAiCompatible {
            if let Ok(token) = env::var("DK_OPENAI_API_KEY") {
                request = request.bearer_auth(token);
            }
        }
        let response = request.send().map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("model listing returned HTTP {}", response.status()));
        }
        match self.backend {
            Backend::Ollama => response
                .json::<OllamaTags>()
                .map(|body| body.models.into_iter().map(|model| model.name).collect())
                .map_err(|e| e.to_string()),
            Backend::OpenAiCompatible | Backend::DeepSeek => response
                .json::<OpenAiModels>()
                .map(|body| body.data.into_iter().map(|model| model.id).collect())
                .map_err(|e| e.to_string()),
        }
    }

    fn chat(&self, model: &str, prompt: &str) -> Result<String, String> {
        match self.backend {
            Backend::Ollama => {
                let response = self
                    .client
                    .post(format!("{}/api/generate", self.base_url))
                    .json(&OllamaGenerate {
                        model,
                        prompt,
                        stream: false,
                    })
                    .send()
                    .map_err(|e| e.to_string())?;
                if !response.status().is_success() {
                    return Err(format!("inference returned HTTP {}", response.status()));
                }
                response
                    .json::<OllamaResponse>()
                    .map(|body| body.response)
                    .map_err(|e| e.to_string())
            }
            Backend::OpenAiCompatible | Backend::DeepSeek => {
                let mut request = self
                    .client
                    .post(format!("{}/chat/completions", self.base_url))
                    .json(&ChatRequest {
                        model,
                        messages: [ChatMessage {
                            role: "user",
                            content: prompt,
                        }],
                        stream: false,
                    });
                let token_name = if self.backend == Backend::DeepSeek {
                    "DK_DEEPSEEK_API_KEY"
                } else {
                    "DK_OPENAI_API_KEY"
                };
                if let Ok(token) = env::var(token_name) {
                    request = request.bearer_auth(token);
                }
                let response = request.send().map_err(|e| e.to_string())?;
                if !response.status().is_success() {
                    return Err(format!("inference returned HTTP {}", response.status()));
                }
                let body = response.json::<ChatResponse>().map_err(|e| e.to_string())?;
                body.choices
                    .into_iter()
                    .next()
                    .map(|choice| choice.message.content)
                    .ok_or_else(|| "inference returned no choices".to_owned())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Task {
    id: u64,
    title: String,
    created_at: u64,
}

fn remote_access_enabled(allow_remote: Option<&str>, api_key: Option<&str>) -> bool {
    allow_remote == Some("1") && api_key.is_some_and(|key| !key.trim().is_empty())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn ledger_path() -> PathBuf {
    env::var_os("DK_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".dk"))
        .join("graveglass.jsonl")
}

fn task_path() -> PathBuf {
    env::var_os("DK_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".dk"))
        .join("tasks.json")
}

fn load_tasks(path: &Path) -> io::Result<Vec<Task>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let contents = fs::read_to_string(path)?;
    serde_json::from_str(&contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn save_tasks(path: &Path, tasks: &[Task]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec_pretty(tasks).map_err(io::Error::other)?;
    let temporary = path.with_extension("json.tmp");
    let mut file = fs::File::create(&temporary)?;
    file.write_all(&data)?;
    file.sync_all()?;
    fs::rename(temporary, path)
}

fn gpu_summary() -> String {
    if Path::new("/dev/kfd").exists() {
        return "AMD compute device node detected (/dev/kfd); ROCm availability not yet validated".into();
    }
    if Path::new("/proc/driver/nvidia/version").exists() {
        return "NVIDIA driver detected; CUDA availability not yet validated".into();
    }
    let drm = Path::new("/sys/class/drm");
    if let Ok(entries) = fs::read_dir(drm) {
        for entry in entries.flatten() {
            let vendor = entry.path().join("device/vendor");
            if fs::read_to_string(vendor)
                .map(|value| value.trim().eq_ignore_ascii_case("0x1002"))
                .unwrap_or(false)
            {
                return "AMD GPU detected through DRM sysfs; compute runtime not validated".into();
            }
        }
    }
    "No supported GPU runtime detected; CPU inference remains available".into()
}

fn print_help() {
    println!(
        "Death Knight — Necropolis local-first control plane\n\
         Usage:\n\
         dk status\n\
         dk models\n\
         dk chat <model> <prompt>\n\
         dk omen rank <metrics.json>\n\
         dk task add <title>\n\
         dk task list\n\
         dk help\n\n\
         Environment:\n\
         DK_OLLAMA_URL       Ollama URL (default http://127.0.0.1:11434)\n\
         DK_OPENAI_BASE_URL  OpenAI-compatible /v1 URL (default http://127.0.0.1:8080/v1)\n\
         DK_OPENAI_API_KEY   Optional bearer token for compatible servers\n\
         DK_ALLOW_REMOTE     Set to 1 to permit DeepSeek cloud inference\n\\
         DK_DEEPSEEK_API_KEY DeepSeek API key (requires DK_ALLOW_REMOTE=1)\n\\
         DK_HOME             State directory (default .dk)"
    );
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("status") => {
            println!("Necropolis: online");
            println!("GPU: {}", gpu_summary());
            match Inference::detect() {
                Some(inference) => {
                    println!("Inference: detected ({})", inference.backend.label());
                    println!("Data boundary: {}", if inference.backend == Backend::DeepSeek { "REMOTE — request content is sent to DeepSeek" } else { "LOCAL — request content stays on the configured local endpoint" });
                    println!("Endpoint: {}", inference.base_url);
                    match inference.models() {
                        Ok(models) => println!("Models: {}", models.len()),
                        Err(error) => println!("Models: unavailable ({error})"),
                    }
                }
                None => {
                    println!("Inference: unavailable");
                    println!("Checked local endpoints; DeepSeek requires DK_ALLOW_REMOTE=1 and DK_DEEPSEEK_API_KEY");
                }
            }
            Ok(())
        }
        Some("models") => {
            let inference = Inference::detect()
                .ok_or_else(|| "no local inference server detected; start Ollama or a compatible server".to_owned())?;
            for model in inference.models()? {
                println!("{model}");
            }
            Ok(())
        }
        Some("chat") if args.len() >= 3 => {
            let inference = Inference::detect()
                .ok_or_else(|| "no local inference server detected".to_owned())?;
            let prompt = args[2..].join(" ");
            let response = inference.chat(&args[1], &prompt)?;
            use sha2::{Digest, Sha256};
            let prompt_hash = format!("{:x}", Sha256::digest(prompt.as_bytes()));
            let response_hash = format!("{:x}", Sha256::digest(response.as_bytes()));
            ledger::append(
                &ledger_path(),
                "inference.completed",
                serde_json::json!({
                    "backend": inference.backend.label(),
                    "data_boundary": if inference.backend == Backend::DeepSeek { "remote" } else { "local" },
                    "model": args[1],
                    "prompt_sha256": prompt_hash,
                    "response_sha256": response_hash
                }),
            )
            .map_err(|error| format!("inference succeeded but provenance recording failed: {error}"))?;
            println!("{response}");
            Ok(())
        }
        Some("omen") if args.get(1).map(String::as_str) == Some("rank") && args.len() == 3 => {
            let ranked = omen::rank_file(Path::new(&args[2]))?;
            let summary: Vec<_> = ranked.iter().enumerate().map(|(index, candidate)| {
                serde_json::json!({
                    "rank": index + 1,
                    "name": candidate.name,
                    "compile_passed": candidate.compile_passed,
                    "tests_passed": candidate.tests_passed,
                    "latency_ms": candidate.latency_ms,
                    "cost_microusd": candidate.cost_microusd
                })
            }).collect();
            ledger::append(
                &ledger_path(),
                "omen.ranking.completed",
                serde_json::json!({"candidate_count": summary.len(), "ranking": summary}),
            ).map_err(|error| format!("Omen ranking completed but provenance recording failed: {error}"))?;
            for (index, candidate) in ranked.iter().enumerate() {
                let outcome = if candidate.compile_passed && candidate.tests_passed { "PASS" } else { "FAIL" };
                println!("#{:02} [{}] {} — {} ms, {} micro-USD", index + 1, outcome, candidate.name, candidate.latency_ms, candidate.cost_microusd);
            }
            Ok(())
        }
        Some("omen") => Err("usage: dk omen rank <metrics.json>".into()),
        Some("ledger") if args.get(1).map(String::as_str) == Some("verify") => {
            let result = ledger::verify(&ledger_path())
                .map_err(|error| format!("Graveglass verification failed: {error}"))?;
            println!("Graveglass: verified {} events", result.entries);
            println!("Head: {}", result.head_hash);
            Ok(())
        }
        Some("ledger") if args.get(1).map(String::as_str) == Some("tail") => {
            let count = args.get(2)
                .map(|value| value.parse::<usize>())
                .transpose()
                .map_err(|_| "ledger tail count must be a non-negative integer".to_owned())?
                .unwrap_or(10);
            for entry in ledger::tail(&ledger_path(), count).map_err(|error| error.to_string())? {
                println!("#{} {} {}", entry.sequence, entry.kind, entry.payload);
            }
            Ok(())
        }
        Some("ledger") if args.get(1).map(String::as_str) == Some("record") && args.len() >= 4 => {
            let raw = args[3..].join(" ");
            let payload = serde_json::from_str(&raw).unwrap_or(serde_json::Value::String(raw));
            let entry = ledger::append(&ledger_path(), &args[2], payload)
                .map_err(|error| error.to_string())?;
            println!("Recorded Graveglass event #{} ({})", entry.sequence, entry.hash);
            Ok(())
        }
        Some("task") if args.get(1).map(String::as_str) == Some("add") && args.len() >= 3 => {
            let path = task_path();
            let mut tasks = load_tasks(&path).map_err(|e| e.to_string())?;
            let id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
            let title = args[2..].join(" ");
            tasks.push(Task { id, title: title.clone(), created_at: now() });
            save_tasks(&path, &tasks).map_err(|e| e.to_string())?;
            ledger::append(
                &ledger_path(),
                "task.created",
                serde_json::json!({"id": id, "title": title, "created_at": now()}),
            ).map_err(|error| format!("task saved but Graveglass recording failed: {error}"))?;
            println!("Created task #{id}: {title}");
            Ok(())
        }
        Some("task") if args.get(1).map(String::as_str) == Some("list") => {
            let tasks = load_tasks(&task_path()).map_err(|e| e.to_string())?;
            if tasks.is_empty() {
                println!("No tasks.");
            } else {
                for task in tasks {
                    println!("#{} {}", task.id, task.title);
                }
            }
            Ok(())
        }
        Some("help") | None => {
            print_help();
            Ok(())
        }
        Some("task") => Err("usage: dk task add <title> | dk task list".into()),
        Some("ledger") => Err("usage: dk ledger verify | dk ledger tail [count] | dk ledger record <kind> <payload>".into()),
        Some("chat") => Err("usage: dk chat <model> <prompt>".into()),
        Some(command) => Err(format!("unknown command: {command}; run dk help")),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(error) = run(&args) {
        eprintln!("dk: {error}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_store_round_trips() {
        let path = env::temp_dir().join(format!("dk-necropolis-{}-tasks.json", std::process::id()));
        let tasks = vec![Task { id: 1, title: "test task".into(), created_at: 42 }];
        save_tasks(&path, &tasks).expect("save task store");
        assert_eq!(load_tasks(&path).expect("load task store"), tasks);
        fs::remove_file(path).expect("remove test store");
    }

    #[test]
    fn gpu_detection_returns_a_status_string() {
        assert!(!gpu_summary().is_empty());
    }

    #[test]
    fn backend_labels_are_stable() {
        assert_eq!(Backend::Ollama.label(), "Ollama");
        assert_eq!(Backend::OpenAiCompatible.label(), "OpenAI-compatible local server");
        assert_eq!(Backend::DeepSeek.label(), "DeepSeek cloud API");
    }

    #[test]
    fn remote_inference_requires_explicit_opt_in_and_a_nonempty_key() {
        assert!(!remote_access_enabled(None, Some("secret")));
        assert!(!remote_access_enabled(Some("0"), Some("secret")));
        assert!(!remote_access_enabled(Some("1"), None));
        assert!(!remote_access_enabled(Some("1"), Some("  ")));
        assert!(remote_access_enabled(Some("1"), Some("secret")));
    }
}
