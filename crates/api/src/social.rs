//! 社交接口：好友、串门、互动（11 个方法）

use anyhow::Result;

use qqfarm_proto::gamepb::{friendpb, interactpb, visitpb};
use qqfarm_proto::service;

use crate::GameClient;

// ==================== 好友 ====================

/// 查好友列表。
pub async fn get_all_friends(client: &GameClient) -> Result<friendpb::GetAllReply> {
    // 带 global_scene_id=1（农场场景）调用 GetAll；但部分账号服务端仍以
    // 1000020 请求参数错误拒绝（2026-12-20 实测：空请求、scene=1、切回农场
    // 场景、SyncAll 后重试均失败，而 GetGameFriends / InteractRecords 正常）。
    // 失败时兜底：从互动记录收集出现过的好友 GID，再用 GetGameFriends
    // 批量查询，至少覆盖常互动的好友，保证每日好友互动与自动偷菜可用。
    let request = friendpb::GetAllRequest {
        global_scene_id: 1,
    };
    match client.call(service::FRIEND, "GetAll", &request).await {
        Ok(reply) => Ok(reply),
        Err(error) => {
            let records = match interact_records(client).await {
                Ok(records) => records,
                Err(_) => return Err(error),
            };
            let mut seen = std::collections::HashSet::new();
            let gids: Vec<i64> = records
                .records
                .iter()
                .map(|record| record.visitor_gid)
                .filter(|gid| *gid > 0 && seen.insert(*gid))
                .collect();
            if gids.is_empty() {
                return Err(error);
            }
            get_game_friends(client, &gids).await
        }
    }
}

/// 查指定玩家的游戏好友信息。
pub async fn get_game_friends(client: &GameClient, gids: &[i64]) -> Result<friendpb::GetAllReply> {
    let request = friendpb::GetGameFriendsRequest {
        gids: gids.to_vec(),
        global_scene_id: 0,
    };
    client
        .call(service::FRIEND, "GetGameFriends", &request)
        .await
}

/// 查好友申请。
pub async fn get_applications(client: &GameClient) -> Result<friendpb::GetApplicationsReply> {
    let request = friendpb::GetApplicationsRequest {};
    client
        .call(service::FRIEND, "GetApplications", &request)
        .await
}

/// 通过好友申请。
pub async fn accept_friends(
    client: &GameClient,
    friend_gids: &[i64],
) -> Result<friendpb::AcceptFriendsReply> {
    let request = friendpb::AcceptFriendsRequest {
        friend_gids: friend_gids.to_vec(),
    };
    client
        .call(service::FRIEND, "AcceptFriends", &request)
        .await
}

/// 删除好友。
pub async fn del_friend(client: &GameClient, friend_gid: i64) -> Result<friendpb::DelFriendReply> {
    let request = friendpb::DelFriendRequest { friend_gid };
    client.call(service::FRIEND, "DelFriend", &request).await
}

/// 按 open_id 同步好友。
pub async fn sync_all_friends(
    client: &GameClient,
    open_ids: &[String],
) -> Result<friendpb::SyncAllReply> {
    let request = friendpb::SyncAllRequest {
        open_ids: open_ids.to_vec(),
        global_scene_id: 0,
    };
    client.call(service::FRIEND, "SyncAll", &request).await
}

// ==================== 串门 ====================

/// 进入好友农场。`reason` 通常为 0。
pub async fn enter_farm(
    client: &GameClient,
    host_gid: i64,
    reason: i32,
) -> Result<visitpb::EnterReply> {
    let request = visitpb::EnterRequest { host_gid, reason };
    client.call(service::VISIT, "Enter", &request).await
}

/// 离开好友农场。
pub async fn leave_farm(client: &GameClient, host_gid: i64) -> Result<visitpb::LeaveReply> {
    let request = visitpb::LeaveRequest { host_gid };
    client.call(service::VISIT, "Leave", &request).await
}

/// 进入好友家园（牧场）。
pub async fn enter_homestead(
    client: &GameClient,
    host_gid: i64,
    reason: i32,
) -> Result<qqfarm_proto::gamepb::ranchpb::EnterHomesteadReply> {
    let request = qqfarm_proto::gamepb::ranchpb::EnterHomesteadRequest { host_gid, reason };
    client
        .call(service::VISIT, "EnterHomestead", &request)
        .await
}

/// 离开好友家园。
pub async fn leave_homestead(
    client: &GameClient,
    host_gid: i64,
) -> Result<qqfarm_proto::gamepb::ranchpb::LeaveHomesteadReply> {
    let request = qqfarm_proto::gamepb::ranchpb::LeaveHomesteadRequest { host_gid };
    client
        .call(service::VISIT, "LeaveHomestead", &request)
        .await
}

// ==================== 互动记录 ====================

/// 查互动记录（谁偷了我的菜等）。
pub async fn interact_records(client: &GameClient) -> Result<interactpb::InteractRecordsReply> {
    client
        .call_empty(service::INTERACT, "InteractRecords")
        .await
}
