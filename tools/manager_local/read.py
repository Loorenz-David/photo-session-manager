"""Readback of the local Manager's own records (MG1·U4; book 09D §14): per item, the task state,
each step's state, its working records (count, minutes, the photographers with an open one); per
test photographer, the open non-task declaration and the last heartbeat. Reads the database directly
(through the simulator's readers where they fit); changes nothing.
"""

from __future__ import annotations

from datetime import datetime, timezone


async def read(sim, skus: list[str], photographers: tuple[str, ...]) -> str:
    from beyo_manager.domain.task_steps.enums import TaskStepStateEnum
    from beyo_manager.models.database import init_db
    from beyo_manager.models.tables.items.item import Item
    from beyo_manager.models.tables.photography.photography_worker_activity import PhotographyWorkerActivity
    from beyo_manager.models.tables.tasks.step_state_record import StepStateRecord
    from beyo_manager.models.tables.tasks.task_item import TaskItem
    from beyo_manager.models.tables.tasks.task_step import TaskStep
    from beyo_manager.models.tables.users.user import User
    from sqlalchemy import select

    await init_db()
    now = datetime.now(timezone.utc)
    users = {cid: name for cid, name in await sim._query(select(User.client_id, User.username))}
    ids = {name: cid for cid, name in users.items()}
    lines: list[str] = []
    for sku in skus:
        found = await sim._query(
            select(Item.client_id, Item.article_number).where(Item.sku == sku, Item.is_deleted.is_(False))
        )
        if not found:
            lines.append(f"{sku}: not in Manager")
            continue
        item_id, article = found[0]
        tasks = [row[0] for row in await sim._query(select(TaskItem.task_id).where(TaskItem.item_id == item_id))]
        if not tasks:
            lines.append(f"{sku} ({article}) no task")
            continue
        for task_id in tasks:
            lines.append(f"{sku} ({article}) task {await sim._task_state(task_id)}")
            steps = await sim._query(
                select(TaskStep.client_id, TaskStep.working_section_name_snapshot, TaskStep.state)
                .where(TaskStep.task_id == task_id)
                .order_by(TaskStep.created_at, TaskStep.client_id)
            )
            for step_id, section, state in steps:
                records = await sim._query(
                    select(StepStateRecord.entered_at, StepStateRecord.exited_at, StepStateRecord.credited_user_id)
                    .where(StepStateRecord.step_id == step_id, StepStateRecord.state == TaskStepStateEnum.WORKING)
                )
                minutes = sum(((exited or now) - entered).total_seconds() for entered, exited, _ in records) / 60
                open_by = sorted(users.get(user, user) for _, exited, user in records if exited is None)
                open_text = f"open {len(open_by)}" + (f", {', '.join(open_by)}" if open_by else "")
                lines.append(
                    f"  step {section}: {state.value} · working records {len(records)} ({open_text}) · {minutes:.1f} min"
                )
    for name in photographers:
        worker = ids.get(name)
        if worker is None:
            lines.append(f"{name}: not in Manager")
            continue
        declaration = await sim._open_declaration(worker)
        beats = await sim._query(
            select(PhotographyWorkerActivity.last_heartbeat_at).where(PhotographyWorkerActivity.worker_id == worker)
        )
        last = beats[0][0].isoformat() if beats and beats[0][0] else "none"
        declared = "none" if declaration is None else f"pause reason {declaration[0]} ({declaration[1] or ''})"
        lines.append(f"{name}: open non-task declaration {declared} · last heartbeat {last}")
    return "\n".join(lines) + "\n"


async def read_data(sim, skus: list[str], photographers: tuple[str, ...]) -> dict:
    """The same records as `read`, as data (MG9: `read --json`, read by the live check). Ids are
    left out except the pause reason of an open declaration (compared, never printed)."""
    from beyo_manager.domain.task_steps.enums import TaskStepStateEnum
    from beyo_manager.models.database import init_db
    from beyo_manager.models.tables.items.item import Item
    from beyo_manager.models.tables.photography.photography_worker_activity import PhotographyWorkerActivity
    from beyo_manager.models.tables.tasks.step_state_record import StepStateRecord
    from beyo_manager.models.tables.tasks.task_item import TaskItem
    from beyo_manager.models.tables.tasks.task_step import TaskStep
    from beyo_manager.models.tables.users.user import User
    from sqlalchemy import select

    await init_db()
    now = datetime.now(timezone.utc)
    users = {cid: name for cid, name in await sim._query(select(User.client_id, User.username))}
    ids = {name: cid for cid, name in users.items()}
    items: dict = {}
    for sku in skus:
        found = await sim._query(
            select(Item.client_id, Item.article_number).where(Item.sku == sku, Item.is_deleted.is_(False))
        )
        if not found:
            items[sku] = None
            continue
        item_id, article = found[0]
        tasks = []
        for (task_id,) in await sim._query(select(TaskItem.task_id).where(TaskItem.item_id == item_id)):
            steps = []
            rows = await sim._query(
                select(TaskStep.client_id, TaskStep.working_section_name_snapshot, TaskStep.state,
                       TaskStep.recorded_time_marked_wrong)
                .where(TaskStep.task_id == task_id)
                .order_by(TaskStep.created_at, TaskStep.client_id)
            )
            for step_id, section, state, marked in rows:
                records = await sim._query(
                    select(StepStateRecord.entered_at, StepStateRecord.exited_at, StepStateRecord.credited_user_id)
                    .where(StepStateRecord.step_id == step_id, StepStateRecord.state == TaskStepStateEnum.WORKING)
                )
                steps.append({
                    "section": section,
                    "state": state.value,
                    "marked": bool(marked),
                    "working_records": len(records),
                    "seconds": sum(((exited or now) - entered).total_seconds() for entered, exited, _ in records),
                    "credited": sorted({users.get(user, user) for _, _, user in records if user}),
                    "open_by": sorted(users.get(user, user) for _, exited, user in records if exited is None),
                })
            tasks.append({"state": await sim._task_state(task_id), "steps": steps})
        items[sku] = {"article": article, "tasks": tasks}
    people: dict = {}
    for name in photographers:
        worker = ids.get(name)
        if worker is None:
            people[name] = None
            continue
        declaration = await sim._open_declaration(worker)
        beats = await sim._query(
            select(PhotographyWorkerActivity.last_heartbeat_at).where(PhotographyWorkerActivity.worker_id == worker)
        )
        people[name] = {
            "declaration": None if declaration is None
            else {"pause_reason_id": declaration[0], "description": declaration[1]},
            "last_heartbeat": beats[0][0].isoformat() if beats and beats[0][0] else None,
        }
    return {"items": items, "photographers": people}
