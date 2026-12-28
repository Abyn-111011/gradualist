use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

type AppState = Arc<Mutex<Store>>;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Task {
    id: String,
    title: String,
    date: Option<String>,
    delegate: Option<String>,
    priority: Option<String>,
    note: Option<String>,
    done: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Habit {
    id: String,
    name: String,
    schedule: Option<String>,
    target: Option<String>,
    color: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct HabitLog {
    id: String,
    habit_id: String,
    date: String,
    done: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Block {
    id: String,
    title: String,
    date: Option<String>,
    start: Option<String>,
    end: Option<String>,
    block_type: Option<String>,
    note: Option<String>,
    minutes: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Note {
    date: String,
    content: String,
}

#[derive(Default)]
struct Store {
    tasks: Vec<Task>,
    habits: Vec<Habit>,
    logs: Vec<HabitLog>,
    blocks: Vec<Block>,
    notes: HashMap<String, Note>,
}

#[derive(Deserialize)]
struct CreateTask {
    title: String,
    date: Option<String>,
    delegate: Option<String>,
    priority: Option<String>,
    note: Option<String>,
}

#[derive(Deserialize)]
struct UpdateTask {
    title: Option<String>,
    date: Option<String>,
    delegate: Option<String>,
    priority: Option<String>,
    note: Option<String>,
    done: Option<bool>,
}

#[derive(Deserialize)]
struct CreateHabit {
    name: String,
    schedule: Option<String>,
    target: Option<String>,
    color: Option<String>,
}

#[derive(Deserialize)]
struct ToggleLog {
    habit_id: String,
    date: String,
}

#[derive(Deserialize)]
struct CreateBlock {
    title: String,
    date: Option<String>,
    start: Option<String>,
    end: Option<String>,
    block_type: Option<String>,
    note: Option<String>,
}

#[derive(Deserialize)]
struct SaveNote {
    content: String,
}

fn seed(store: &mut Store) {
    let today = "2026-12-28";
    let tomorrow = "2026-12-29";

    store.tasks = vec![
        Task {
            id: Uuid::new_v4().to_string(),
            title: "Review morning notes".into(),
            date: Some(today.into()),
            delegate: Some("Me".into()),
            priority: Some("high".into()),
            note: Some("Check yesterday's journal before planning".into()),
            done: false,
        },
        Task {
            id: Uuid::new_v4().to_string(),
            title: "Send weekly summary".into(),
            date: Some(today.into()),
            delegate: Some("Alex".into()),
            priority: Some("medium".into()),
            note: None,
            done: true,
        },
        Task {
            id: Uuid::new_v4().to_string(),
            title: "Update habit tracker".into(),
            date: Some(today.into()),
            delegate: Some("Me".into()),
            priority: Some("low".into()),
            note: None,
            done: false,
        },
        Task {
            id: Uuid::new_v4().to_string(),
            title: "Prepare sprint demo".into(),
            date: Some(tomorrow.into()),
            delegate: Some("Sam".into()),
            priority: Some("high".into()),
            note: None,
            done: false,
        },
        Task {
            id: Uuid::new_v4().to_string(),
            title: "Read design docs".into(),
            date: None,
            delegate: Some("Me".into()),
            priority: Some("medium".into()),
            note: None,
            done: false,
        },
    ];

    store.habits = vec![
        Habit {
            id: Uuid::new_v4().to_string(),
            name: "Morning walk".into(),
            schedule: Some("daily".into()),
            target: Some("5x / week".into()),
            color: Some("#8da39a".into()),
        },
        Habit {
            id: Uuid::new_v4().to_string(),
            name: "Read 20 pages".into(),
            schedule: Some("daily".into()),
            target: Some("7x / week".into()),
            color: Some("#c48a5e".into()),
        },
        Habit {
            id: Uuid::new_v4().to_string(),
            name: "Deep work block".into(),
            schedule: Some("weekdays".into()),
            target: Some("4x / week".into()),
            color: Some("#b69db7".into()),
        },
        Habit {
            id: Uuid::new_v4().to_string(),
            name: "Evening journal".into(),
            schedule: Some("daily".into()),
            target: Some("6x / week".into()),
            color: Some("#6b9080".into()),
        },
    ];

    // Seed habit logs for the last 14 days so charts look filled
    let mut logs = Vec::new();
    let habit_ids: Vec<String> = store.habits.iter().map(|h| h.id.clone()).collect();
    for i in 0..14 {
        let d = chrono_date_offset(i);
        for hid in &habit_ids {
            if fastrand_bool() {
                logs.push(HabitLog {
                    id: Uuid::new_v4().to_string(),
                    habit_id: hid.clone(),
                    date: d,
                    done: true,
                });
            }
        }
    }
    store.logs = logs;

    store.blocks = vec![
        Block {
            id: Uuid::new_v4().to_string(),
            title: "Deep work".into(),
            date: Some(today.into()),
            start: Some("09:00".into()),
            end: Some("10:30".into()),
            block_type: Some("focus".into()),
            note: Some("No notifications".into()),
            minutes: Some(90),
        },
        Block {
            id: Uuid::new_v4().to_string(),
            title: "Team sync".into(),
            date: Some(today.into()),
            start: Some("11:00".into()),
            end: Some("11:45".into()),
            block_type: Some("task".into()),
            note: None,
            minutes: Some(45),
        },
        Block {
            id: Uuid::new_v4().to_string(),
            title: "Writing".into(),
            date: Some(today.into()),
            start: Some("14:00".into()),
            end: Some("15:30".into()),
            block_type: Some("task".into()),
            note: None,
            minutes: Some(90),
        },
    ];

    store.notes.insert(
        today.into(),
        Note {
            date: today.into(),
            content: "Felt focused this morning. The walk helped clear the head before deep work.\n\nTomorrow: finish the demo prep and send the summary by noon.".into(),
        },
    );
}

// Simple date math without chrono dependency
fn chrono_date_offset(days_ago: i32) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let offset = now - (days_ago as i64 * 86400);
    let dt = unix_to_date(offset);
    dt
}

fn unix_to_date(secs: i64) -> String {
    // Approximate Gregorian conversion from Unix epoch
    let mut days = secs / 86400;
    let mut year = 1970;
    loop {
        let days_in_year = if is_leap(year) { 366 } else { 365 };
        if days < days_in_year {
            break;
        }
        days -= days_in_year;
        year += 1;
    }
    let leap = is_leap(year);
    let month_days = [
        31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
    ];
    let mut month = 0;
    for &md in &month_days {
        if days < md {
            break;
        }
        days -= md;
        month += 1;
    }
    format!("{:04}-{:02}-{:02}", year, month + 1, days + 1)
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn fastrand_bool() -> bool {
    // Deterministic-ish pseudo random without external crate
    use std::collections::hash_map::RandomState;
    use std::hash::{Hash, Hasher};
    let s = RandomState::new();
    let mut hasher = s.build_hasher();
    std::time::SystemTime::now().hash(&mut hasher);
    let val = hasher.finish();
    val % 2 == 0
}

async fn get_tasks(State(store): State<AppState>) -> Json<Value> {
    let s = store.lock().await;
    Json(serde_json::to_value(&s.tasks).unwrap())
}

async fn post_task(
    State(store): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Json<Value> {
    let mut s = store.lock().await;
    let task = Task {
        id: Uuid::new_v4().to_string(),
        title: payload.title,
        date: payload.date,
        delegate: payload.delegate,
        priority: payload.priority,
        note: payload.note,
        done: false,
    };
    s.tasks.push(task.clone());
    Json(serde_json::to_value(&task).unwrap())
}

async fn put_task(
    Path(id): Path<String>,
    State(store): State<AppState>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Value>, StatusCode> {
    let mut s = store.lock().await;
    let task = s.tasks.iter_mut().find(|t| t.id == id);
    match task {
        Some(t) => {
            if let Some(v) = payload.title { t.title = v; }
            if let Some(v) = payload.date { t.date = Some(v); }
            if let Some(v) = payload.delegate { t.delegate = Some(v); }
            if let Some(v) = payload.priority { t.priority = Some(v); }
            if let Some(v) = payload.note { t.note = Some(v); }
            if let Some(v) = payload.done { t.done = v; }
            Ok(Json(serde_json::to_value(t).unwrap()))
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete_task(Path(id): Path<String>, State(store): State<AppState>) -> StatusCode {
    let mut s = store.lock().await;
    let len = s.tasks.len();
    s.tasks.retain(|t| t.id != id);
    if s.tasks.len() < len { StatusCode::NO_CONTENT } else { StatusCode::NOT_FOUND }
}

async fn get_habits(State(store): State<AppState>) -> Json<Value> {
    let s = store.lock().await;
    Json(serde_json::to_value(&s.habits).unwrap())
}

async fn post_habit(
    State(store): State<AppState>,
    Json(payload): Json<CreateHabit>,
) -> Json<Value> {
    let mut s = store.lock().await;
    let habit = Habit {
        id: Uuid::new_v4().to_string(),
        name: payload.name,
        schedule: payload.schedule,
        target: payload.target,
        color: payload.color,
    };
    s.habits.push(habit.clone());
    Json(serde_json::to_value(&habit).unwrap())
}

async fn toggle_log(
    State(store): State<AppState>,
    Json(payload): Json<ToggleLog>,
) -> Json<Value> {
    let mut s = store.lock().await;
    match s.logs.iter_mut().find(|l| l.habit_id == payload.habit_id && l.date == payload.date) {
        Some(l) => { l.done = !l.done; Json(serde_json::to_value(l).unwrap()) }
        None => {
            let log = HabitLog {
                id: Uuid::new_v4().to_string(),
                habit_id: payload.habit_id,
                date: payload.date,
                done: true,
            };
            s.logs.push(log.clone());
            Json(serde_json::to_value(&log).unwrap())
        }
    }
}

async fn get_logs(State(store): State<AppState>) -> Json<Value> {
    let s = store.lock().await;
    Json(serde_json::to_value(&s.logs).unwrap())
}

async fn get_blocks(State(store): State<AppState>) -> Json<Value> {
    let s = store.lock().await;
    Json(serde_json::to_value(&s.blocks).unwrap())
}

async fn post_block(
    State(store): State<AppState>,
    Json(payload): Json<CreateBlock>,
) -> Json<Value> {
    let mut s = store.lock().await;
    let minutes = payload
        .start
        .as_ref()
        .and_then(|s| payload.end.as_ref().map(|e| (e, s)))
        .map(|(end, start)| {
            let parse = |t: &str| t.split(':').next().and_then(|p| p.parse::<i32>().ok()).unwrap_or(0);
            let end_h = parse(end);
            let start_h = parse(start);
            (end_h - start_h).max(0) * 60
        });
    let block = Block {
        id: Uuid::new_v4().to_string(),
        title: payload.title,
        date: payload.date,
        start: payload.start,
        end: payload.end,
        block_type: payload.block_type,
        note: payload.note,
        minutes,
    };
    s.blocks.push(block.clone());
    Json(serde_json::to_value(&block).unwrap())
}

async fn get_notes(State(store): State<AppState>) -> Json<Value> {
    let s = store.lock().await;
    let vec: Vec<Note> = s.notes.values().cloned().collect();
    Json(serde_json::to_value(&vec).unwrap())
}

async fn save_note(
    Path(date): Path<String>,
    State(store): State<AppState>,
    Json(payload): Json<SaveNote>,
) -> Json<Value> {
    let mut s = store.lock().await;
    let note = Note { date: date.clone(), content: payload.content };
    s.notes.insert(date, note.clone());
    Json(serde_json::to_value(&note).unwrap())
}

async fn get_stats(State(store): State<AppState>) -> Json<Value> {
    let s = store.lock().await;
    let total = s.tasks.len();
    let done = s.tasks.iter().filter(|t| t.done).count();
    let focus_minutes: i32 = s.blocks.iter()
        .filter(|b| b.block_type.as_deref() == Some("focus"))
        .filter_map(|b| b.minutes)
        .sum();
    let habit_total = s.habits.len();
    Json(serde_json::json!({
        "tasks_total": total,
        "tasks_done": done,
        "habits_total": habit_total,
        "focus_minutes": focus_minutes,
    }))
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Mutex::new(Store::default()));
    {
        let mut s = store.lock().await;
        seed(&mut s);
    }

    let app = Router::new()
        // API
        .route("/api/tasks", get(get_tasks).post(post_task))
        .route("/api/tasks/:id", put(put_task).delete(delete_task))
        .route("/api/habits", get(get_habits).post(post_habit))
        .route("/api/logs", get(get_logs))
        .route("/api/logs/toggle", post(toggle_log))
        .route("/api/blocks", get(get_blocks).post(post_block))
        .route("/api/notes", get(get_notes))
        .route("/api/notes/:date", post(save_note))
        .route("/api/stats", get(get_stats))
        // Static frontend
        .fallback_service(tower_http::services::ServeDir::new("static"))
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("gradualist running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
