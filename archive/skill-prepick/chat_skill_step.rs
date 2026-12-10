// Archived from app/desktop/src-tauri/src/chat.rs (impl ChatDesk), 2026-12-09. See README.md.

    /// 3c: skills, like Claude (K-AI). The model sees only names and descriptions and picks one or
    /// none; code checks the pick is a real, switched-on skill. Only then are its instructions read,
    /// and extra files only if the model asks for them. Returns the note the answering model reads.
    pub fn skill_step(
        &self,
        port: u16,
        model: &str,
        cancel: &AtomicBool,
        desk: &ModelsDesk,
        text: &str,
        emit: &mut dyn FnMut(ChatEvent),
    ) -> Option<String> {
        use superapp_engine::skills;
        self.set_turn_skill(None);
        let store = self.skills.as_ref()?;
        let on = store.enabled();
        if on.is_empty() {
            return None;
        }
        let t = std::time::Instant::now();
        let menu: Vec<(String, String)> = on.iter().map(|r| (r.name.clone(), r.description.clone())).collect();
        let names: Vec<String> = on.iter().map(|r| r.name.clone()).collect();
        let bags: Vec<skills::Skill> = on
            .iter()
            .map(|r| skills::Skill { name: r.name.clone(), description: r.description.clone(), body: String::new(), extra: vec![] })
            .collect();
        // the word match is only a hint for the model
        let hint: Vec<String> = match skills::pick(&bags, text) {
            skills::Pick::Sure(i) => vec![names[i].clone()],
            skills::Pick::Unsure(v) => v.into_iter().take(3).map(|i| names[i].clone()).collect(),
            skills::Pick::None => vec![],
        };
        let ask = |msgs: Vec<Msg>, max: u32| stream::chat(port, model, &msgs, Some(max), cancel, &mut |_| {}).ok().map(|a| a.text);
        let raw = ask(skills::pick_messages(&menu, &hint, &self.history(), text), 80)?;
        let Some(name) = skills::parse_pick(&raw, &names) else {
            desk.log("skill", "none", format!("pick_ms:{} hint:{}", t.elapsed().as_millis(), hint.join(",")));
            return None;
        };
        let skill = store.read(&name).ok()?;
        emit(ChatEvent::Skill { step: "read".into(), name: name.clone(), detail: String::new() });
        let row = store.row(&name)?;
        const TEXT: &[&str] = &["md", "txt", "csv", "json", "yaml", "yml", "tsv", "xml", "html"];
        let readable: Vec<String> = row
            .files
            .iter()
            .filter(|f| f.rsplit_once('.').is_some_and(|(_, x)| TEXT.contains(&x.to_ascii_lowercase().as_str())))
            .cloned()
            .collect();
        let mut files = vec![];
        if !readable.is_empty() && !cancel.load(Ordering::SeqCst) {
            if let Some(r) = ask(skills::files_messages(&name, &skill.body, &readable, text), 120) {
                for f in skills::parse_files(&r, &readable) {
                    if let Ok(body) = store.read_file(&name, &f) {
                        emit(ChatEvent::Skill { step: "file".into(), name: name.clone(), detail: f.clone() });
                        files.push((f, body));
                    }
                }
            }
        }
        let mut note = skills::skill_note(&name, &skill.body, &files);
        if row.has_scripts {
            let scripts: Vec<&String> = row.files.iter().filter(|f| f.ends_with(".py")).collect();
            if self.tools.code.is_some() && !scripts.is_empty() {
                // K-U5: the skill's Python scripts run only inside the locked code box
                self.set_turn_skill(Some(name.clone()));
                emit(ChatEvent::Skill { step: "scripts_ready".into(), name: name.clone(), detail: String::new() });
                note.push_str(&format!("\nThis skill has Python scripts: {}. To use one, call run_code with skill_files set to it (copied read-only into in/<file name>) and run it from your code, e.g. runpy.run_path('in/<file name>', run_name='__main__'). Other kinds of scripts can't run here.", scripts.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")));
            } else {
                emit(ChatEvent::Skill { step: "scripts_wait".into(), name: name.clone(), detail: String::new() });
            }
        }
        desk.log("skill", &name, format!("pick_ms:{} files:{} hint:{}", t.elapsed().as_millis(), files.len(), hint.join(",")));
        Some(note)
    }

