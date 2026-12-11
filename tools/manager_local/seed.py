"""The local Manager's seed (book 09D §14.1), after the simulator's `_seed`.

One workspace; photographers `psm-test`, `psm-test-2` in the Photography section; one personal
pause reason `Product photos` (no per-worker restriction, so both may use it); items
`PSMT-01`…`PSMT-05` with article numbers `PSMA-01`…`PSMA-05`:

| SKU     | Category              | Task and steps                                                    |
|---------|-----------------------|-------------------------------------------------------------------|
| PSMT-01 | Armchair (seat), an upholstery | in work; Restoration done; Photography pending (its only open step) |
| PSMT-02 | Sideboard (wood)      | READY; Restoration done; no Photography step                      |
| PSMT-03 | none                  | in work; Restoration pending (open); no Photography step          |
| PSMT-04 | none                  | no task                                                           |
| PSMT-05 | none                  | in work; Photography pending, never started                       |

Manager's models are imported here, i.e. only after the simulator configured the environment.
"""

from __future__ import annotations

from datetime import datetime, timedelta, timezone
from uuid import uuid4


async def seed() -> dict:
    from beyo_manager.domain.items.enums import ItemMajorCategoryEnum, ItemUpholsterySourceEnum
    from beyo_manager.domain.pause_reasons.enums import PauseTypeEnum
    from beyo_manager.domain.roles.enums import RoleNameEnum
    from beyo_manager.domain.task_steps.enums import TaskStepStateEnum as SS
    from beyo_manager.domain.tasks.enums import TaskItemRoleEnum, TaskStateEnum as TS, TaskTypeEnum
    from beyo_manager.models.database import get_db_session
    from beyo_manager.models.tables.items.item import Item
    from beyo_manager.models.tables.items.item_category import ItemCategory
    from beyo_manager.models.tables.items.item_upholstery import ItemUpholstery
    from beyo_manager.models.tables.pause_reasons.pause_reason import PauseReason
    from beyo_manager.models.tables.roles.role import Role
    from beyo_manager.models.tables.roles.workspace_role import WorkspaceRole
    from beyo_manager.models.tables.tasks.step_state_record import StepStateRecord
    from beyo_manager.models.tables.tasks.task import Task
    from beyo_manager.models.tables.tasks.task_item import TaskItem
    from beyo_manager.models.tables.tasks.task_step import TaskStep
    from beyo_manager.models.tables.users.user import User
    from beyo_manager.models.tables.working_sections.working_section import WorkingSection
    from beyo_manager.models.tables.working_sections.working_section_membership import WorkingSectionMembership
    from beyo_manager.models.tables.workspaces.workspace import Workspace
    from beyo_manager.models.tables.workspaces.workspace_membership import WorkspaceMembership
    from sqlalchemy import select

    now = datetime.now(timezone.utc)
    out: dict = {"workers": {}, "items": {}}
    async for session in get_db_session():
        async with session.begin():
            admin = User(username="psm-local-admin", email=f"psm-local-admin-{uuid4().hex[:6]}@example.com", password="x")
            workspace = Workspace(name="psm-local-manager")
            session.add_all([admin, workspace])
            await session.flush()
            ws = workspace.client_id
            out["workspace_id"] = ws
            photography = WorkingSection(workspace_id=ws, name="Photography", created_by_id=admin.client_id)
            restoration = WorkingSection(workspace_id=ws, name="Restoration", created_by_id=admin.client_id)
            reason = PauseReason(
                workspace_id=ws, name="Product photos", pause_type=PauseTypeEnum.PERSONAL,
                requires_description=False, created_by_id=admin.client_id,
            )
            armchair = ItemCategory(
                workspace_id=ws, name="Armchair", major_category=ItemMajorCategoryEnum.SEAT,
                created_by_id=admin.client_id,
            )
            sideboard = ItemCategory(
                workspace_id=ws, name="Sideboard", major_category=ItemMajorCategoryEnum.WOOD,
                created_by_id=admin.client_id,
            )
            session.add_all([photography, restoration, reason, armchair, sideboard])
            role = await session.scalar(select(Role).where(Role.name == RoleNameEnum.WORKER))
            if role is None:
                role = Role(name=RoleNameEnum.WORKER)
                session.add(role)
            await session.flush()
            out["reason_id"] = reason.client_id
            workspace_role = WorkspaceRole(workspace_id=ws, role_id=role.client_id)
            session.add(workspace_role)
            await session.flush()

            for username in ("psm-test", "psm-test-2"):
                user = User(username=username, email=f"{username}-{uuid4().hex[:6]}@example.com", password="x")
                session.add(user)
                await session.flush()
                session.add(WorkspaceMembership(
                    user_id=user.client_id, workspace_id=ws, workspace_role_id=workspace_role.client_id, is_active=True,
                ))
                session.add(WorkingSectionMembership(
                    workspace_id=ws, working_section_id=photography.client_id, user_id=user.client_id,
                    assigned_at=now, assigned_by_id=admin.client_id,
                ))
                await session.flush()
                out["workers"][username] = user.client_id

            async def item(n: int, *, category=None, upholstery=False, task_state=None, steps=()) -> None:
                sku, article = f"PSMT-0{n}", f"PSMA-0{n}"
                row = Item(
                    workspace_id=ws, sku=sku, article_number=article,
                    item_category_id=category.client_id if category is not None else None,
                    can_have_upholstery=upholstery,
                )
                session.add(row)
                await session.flush()
                if upholstery:
                    session.add(ItemUpholstery(
                        workspace_id=ws, item_id=row.client_id, name="Velvet Moss", code="VM-22",
                        source=ItemUpholsterySourceEnum.INTERNAL, created_by_id=admin.client_id,
                    ))
                entry = {"item_id": row.client_id, "task_id": None}
                if task_state is not None:
                    task = Task(
                        workspace_id=ws, task_scalar_id=int(uuid4().hex[:7], 16), task_type=TaskTypeEnum.INTERNAL,
                        state=task_state, created_by_id=admin.client_id,
                    )
                    session.add(task)
                    await session.flush()
                    session.add(TaskItem(
                        workspace_id=ws, task_id=task.client_id, item_id=row.client_id,
                        role=TaskItemRoleEnum.PRIMARY, created_by_id=admin.client_id,
                    ))
                    entry["task_id"] = task.client_id
                    for section, state in steps:
                        section_row = photography if section == "photography" else restoration
                        step = TaskStep(
                            workspace_id=ws, task_id=task.client_id, working_section_id=section_row.client_id,
                            working_section_name_snapshot=section_row.name, state=state,
                            created_by_id=admin.client_id, assigned_worker_id=None,
                        )
                        session.add(step)
                        await session.flush()
                        if state not in (SS.COMPLETED, SS.SKIPPED):
                            record = StepStateRecord(
                                workspace_id=ws, step_id=step.client_id, state=state,
                                entered_at=now - timedelta(hours=1), created_by_id=admin.client_id,
                                credited_user_id=admin.client_id,
                            )
                            session.add(record)
                            await session.flush()
                            step.latest_state_record_id = record.client_id
                await session.flush()
                out["items"][sku] = entry

            await item(1, category=armchair, upholstery=True, task_state=TS.WORKING,
                       steps=[("restoration", SS.COMPLETED), ("photography", SS.PENDING)])
            await item(2, category=sideboard, task_state=TS.READY, steps=[("restoration", SS.COMPLETED)])
            await item(3, task_state=TS.WORKING, steps=[("restoration", SS.PENDING)])
            await item(4)
            await item(5, task_state=TS.WORKING, steps=[("photography", SS.PENDING)])
    return out
