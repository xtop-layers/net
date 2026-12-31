//! Command flag parsing for the net quick commands.

#[derive(Debug, Default)]
pub(crate) struct Options {
    pub json: bool,
    pub all: bool,
    pub limit: Option<usize>,
    pub sort: Option<String>,
}

impl Options {
    pub(crate) fn parse(command: &str, args: &[String]) -> Result<Self, String> {
        let mut options = Self::default();
        let mut index = 0usize;
        while index < args.len() {
            let arg = args[index].as_str();
            match arg {
                "--json" => {
                    options.json = true;
                    index += 1;
                }
                "--all" => {
                    options.all = true;
                    index += 1;
                }
                "--limit" => {
                    let Some(value) = args.get(index + 1) else {
                        return Err("--limit needs a number".to_string());
                    };
                    let limit = value
                        .parse::<usize>()
                        .map_err(|_| format!("invalid --limit value '{value}'"))?;
                    options.limit = Some(limit.clamp(1, 100));
                    index += 2;
                }
                "--sort" => {
                    let Some(value) = args.get(index + 1) else {
                        return Err("--sort needs rx, tx or total".to_string());
                    };
                    if !matches!(value.as_str(), "rx" | "tx" | "total") {
                        return Err(format!(
                            "invalid --sort value '{value}' (use rx, tx or total)"
                        ));
                    }
                    options.sort = Some(value.clone());
                    index += 2;
                }
                other if other.starts_with('-') => {
                    return Err(format!(
                        "unknown option '{other}' for '{command}'; run 'xtop net {command} --help'"
                    ));
                }
                other => {
                    return Err(format!("unexpected argument '{other}'"));
                }
            }
        }
        options.validate(command)?;
        Ok(options)
    }

    fn validate(&self, command: &str) -> Result<(), String> {
        match command {
            "summary" | "interfaces" if self.limit.is_some() || self.sort.is_some() => {
                Err(format!("--limit/--sort are not valid for '{command}'"))
            }
            "summary" | "interfaces" | "processes" => Ok(()),
            "routes" | "dns" if self.all || self.limit.is_some() || self.sort.is_some() => {
                Err(format!("only --json is valid for '{command}'"))
            }
            _ => Ok(()),
        }
    }
}
