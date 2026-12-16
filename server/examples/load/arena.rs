//! Each pilot observes only the last host broadcast. Between broadcasts
//! send two consecutive samples, one nominal tick apart, on each socket.
use super::*;
use game::crosswind::{session, Match, COUNTDOWN};

pub(super) async fn measure(
    config: &Settings,
    mut sockets: Vec<Socket>,
    mode: Mode,
) -> Result<Results> {
    for guest in &mut sockets[1..] {
        send(guest, Message::text(r#"{"type":"ready"}"#)).await?;
    }
    loop {
        let Message::Text(raw) = receive(&mut sockets[0]).await? else {
            return Err(format!("early start; {FIX}"));
        };
        let state: Value =
            serde_json::from_str(&raw).map_err(|_| format!("missing roster; {FIX}"))?;
        if state["ready"]
            .as_array()
            .is_some_and(|r| r.len() == MAX && r[1..].iter().all(|v| *v == true))
        {
            break;
        }
    }
    send(&mut sockets[0], Message::text(r#"{"type":"ready"}"#)).await?;
    let checkpoints = try_join_all(sockets.iter_mut().map(|s| binary(s, session::JOIN))).await?;
    let mut game = Match::new(mode, MAX).unwrap();
    for (i, (packet, _)) in checkpoints.iter().enumerate() {
        if *packet != session::join(1, i, &game) {
            return Err(format!("wrong arena checkpoint; {FIX}"));
        }
    }
    let mut result = Results {
        checkpoint: checkpoints[0].0.len(),
        ..Default::default()
    };
    let mut pending = vec![VecDeque::new(); MAX];
    let mut previous = [Instant::now(); MAX];
    let mut started = previous[0];
    let mut last = [0; MAX];
    let mut kills = 0;
    let mut receipt = 0;
    for tick in (2..=config.ticks + config.warmup).step_by(2) {
        let next = tokio::time::Instant::now() + Duration::from_nanos(1_000_000_000 / 60);
        let seen = (receipt != 0).then(|| game::crosswind::Sight::capture(&game));
        for seq in [tick - 1, tick] {
            if seq == tick {
                tokio::time::sleep_until(next).await;
            }
            let controls = std::array::from_fn(|i| game.pilot(i));
            for (i, s) in sockets.iter_mut().enumerate() {
                let packet = session::command(
                    1,
                    Sample {
                        sequence: seq,
                        controls: controls[i],
                    },
                    receipt,
                );
                if seq > config.warmup {
                    result.commands += packet.len();
                }
                pending[i].push_back((seq, Instant::now()));
                result.max_lead = result.max_lead.max(pending[i].len());
                send(s, Message::binary(packet)).await?;
            }
            game.step_seen(controls, [seen.as_ref(); MAX]);
        }
        let frames = try_join_all(sockets.iter_mut().map(|s| binary(s, session::UPDATE))).await?;
        let b = &frames[0].0;
        if b.len() < 5
            || b[1..5] != 1u32.to_le_bytes()
            || frames.iter().any(|(packet, _)| packet != b)
        {
            return Err(format!("arena clients disagree; {FIX}"));
        }
        let frame: session::Broadcast =
            data::decode(&b[5..]).map_err(|_| format!("bad arena frame; {FIX}"))?;
        receipt = frame.receipt;
        game = frame.m;
        if game.winner.is_some() {
            return Err("match finished; fix: shorten --ticks".into());
        }
        if game.tick != tick
            || game.mode != mode
            || game.away != 0
            || usize::from(game.count) != MAX
        {
            return Err(format!("roster change or gap at tick {tick}; {FIX}"));
        }
        if tick == config.warmup {
            started = frames.iter().map(|(_, at)| *at).max().unwrap();
            result.ready_ms = wall_ms();
        }
        for (i, (_, at)) in frames.iter().enumerate() {
            let ack = frame.acks[i];
            if !(last[i]..=tick).contains(&ack) {
                return Err(format!("invalid acknowledgment; {FIX}"));
            }
            last[i] = ack;
            while let Some(&(seq, t)) = pending[i].front().filter(|(s, _)| *s <= ack) {
                if seq > config.warmup {
                    result.ack.push(ms(*at - t));
                }
                pending[i].pop_front();
            }
            if tick > config.warmup {
                result.gaps.push(ms(*at - previous[i]));
            }
            previous[i] = *at;
        }
        if tick > config.warmup {
            result.payload += MAX * b.len();
            if tick > COUNTDOWN {
                result.battle += 2;
            }
        }
        let total = game
            .roster()
            .iter()
            .map(|p| u64::from(p.kills))
            .sum::<u64>();
        if tick > config.warmup {
            result.eliminations += total - kills;
        }
        kills = total;
    }
    result.finished_ms = wall_ms();
    result
        .hz
        .push(f64::from(config.ticks) / (*previous.iter().max().unwrap() - started).as_secs_f64());
    for s in &mut sockets {
        send(s, Message::text(r#"{"type":"leave"}"#)).await?;
    }
    Ok(result)
}
