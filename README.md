# MovieLog

> *Interactive English learning through local `.mkv` movies.*
> Shift from passive viewer to active learner: practice *listening*, *speaking*, *reading*, and *writing* directly with your own local `.mkv` movies, interactive subtitles, and local AI.

## 🎯 Project Vision
An **offline-first**, privacy-focused native desktop application designed to turn any local video file (`.mkv`) into an interactive English learning session. Instead of relying on cloud APIs or passive media players, MovieLog leverages local AI models (via **Ollama**) to deliver scene-aware context, guided exercises, and *shadowing* practice.

## ✨ Planned Features (Roadmap)
- **Interactive Subtitles:** Click any word or phrase to pause playback and get a translation plus scene-specific contextual explanation.
- **Smart Pre-processing:** Initial subtitle analysis to detect *phrasal verbs*, idioms, and key learning moments before watching.
- **Guided Contextual Menu (No Open Chat):** Predefined quick actions on manual pause (explain expression, quick question up to the current timestamp, *writing* challenge, and *shadowing*).
- **Speech Training (*Shadowing*):** Microphone capture and local transcription to practice pronunciation and fluency.
- **Vocabulary Bank & Gamification:** Local log of saved words, phrases, and timestamps to review through mini-games.
- **Local-First with Optional Cloud Sync:** Local SQLite database as the source of truth, designed with future cloud synchronization in mind.

## 🛠️ Tech Stack
- **Desktop Framework:** [Tauri v2](https://v2.tauri.app/) (Rust)
- **Frontend:** React + TypeScript (`strict`) + Vite + Tailwind CSS
- **Local Database:** SQLite (WAL mode, UUIDv4, sync-ready schema)
- **Media Processing:** FFmpeg *(Phase 2)*
- **Local AI:** Ollama *(Phase 3)*

## 🏗️ Architecture
The project follows **Clean Architecture** and security-by-design principles:
- `src-tauri/src/domain`: Business entities and contracts (traits).
- `src-tauri/src/application`: Use cases and DTOs.
- `src-tauri/src/infrastructure`: SQLite, migrations, configuration, and external adapters.
- `src-tauri/src/presentation`: Thin Tauri commands with strict input validation.

## 📄 License
Distributed under the MIT License. See `LICENSE` for more information.
