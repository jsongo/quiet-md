# 设计：移除云同步端到端加密（0.2.14）

状态：0.2.14（2026-12-18）。用户定（2026-12-16，按账号鉴权、对齐飞书云文档；12-18「直接切换到新版，只要保证老用户不要 Break 就行。以后找一个版本将这些遗留逻辑彻底清理掉」）。对外说法统一为「传输加密和存储加密」。取代 [cloud-e2ee.md](cloud-e2ee.md)，那份只留作 0.2.8–0.2.13 的格式说明，迁移读旧数据时照它解。

为什么：端到端加密让服务器读不了文件，导出、网页历史、丢了全部设备后的找回、将来的 AI 和搜索都只能在设备上做；恢复码、配对、「允许」把多设备同步变成了要教的事。正式环境 580 个用户里 255 个有加密的库（341 个），绝大多数只是默认开着。

## 1. 用户看到的

- 新版本不再加密，也没有任何加密的设置、配对、恢复码、恢复密码界面。
- **老用户不 break（硬要求）。** 0.2.8–0.2.13 持有密钥的设备会把它同步的每个明文文件夹重新加密，服务端拒绝的话它这个文件夹就同步失败，没有「放弃、照明文同步」的路。所以：账号里只要还有加密版本（0.2.7–0.2.13）的应用在 30 天内同步过，加密的文件夹就保持加密，0.2.14 照旧加密同步，界面上什么都不说；旧设备新建、或重新加密的文件夹也照旧。
- 那些旧应用都更新了（或 30 天没再出现），0.2.14 下次同步时在本机把文件夹转成普通的云端文件夹（状态行「正在整理云端文件夹… N%」），历史版本原样保留。之后其他设备照常同步。
- 这台设备拿不到密钥（过渡期新装、没有系统同步副本）的文件夹：「需要处理」里一行，说明本机文件完好，把其他设备上的 Quiet 更新到最新版就会自动转好；也可以「输入恢复码…」。恢复码只在内存里用一次，不落盘；用恢复码打开的会立即转换（这是用户自己的选择），还在旧版本的设备对这个文件夹会提示「请更新」。网页和 CLI（`quiet sync enter-code`）同样。
- 绕不开「请更新」的只有两种：超过 30 天没用的旧设备，在账号的文件夹转完之后才回来（转过的文件夹 426；它想再加密任何文件夹也 426）；以及上一条用户用恢复码强制转换的文件夹。两种都不丢数据：旧设备本机文件不动，更新后接着同步。
- 账号下所有文件夹都转完 35 天后，本机的设备密钥、托管在 iCloud 钥匙串 / Google Block Store 的副本、`e2ee/` 目录自动删除。35 天对齐备份过期。

## 2. 迁移（`local::decrypt_folder`）

1. 同步前（`sync_in` 的开头），链接的库还是加密的就先转。需要密钥：设备在设备名单上的本机密钥（`account::unlock`），没有就看托管副本（只读，`Home::unlocked` 的回退），再没有就看这次运行里输过的恢复码（`account::open_held`）。都没有：`Error::Locked`。
2. 从服务器的日志拿全部 commit，从旧到新逐个解开、校验签名，复制成明文 commit：时间、设备、说明照旧，`Commit.migrated_from` 记原来的 sha。内容相同的对象 id 相同，已经上去的不再传。
3. `POST /v1/libraries/:id/decrypt { expect, commits }`：服务器在一个事务里核对 head 仍是 `expect`、新链完整，然后把 head 换成明文链、`enc = 'none'`、写 `decrypted_at`、把文件数和大小写回 `libraries`（加密时服务器看不到，转完列表不能显示 0 个文件），加密对象交给下一次回收（立即）。`library_keys` 留 35 天再由每小时的 Cron（`ops.due`）删：0.2.8–0.2.13 同步一个库时先读它的密钥，读不到一律当「已锁定」（叫人去输恢复码，没用），留着密钥它才能走到 head、拿到 426 显示「请更新」（12-18 staging 实测）。
4. 中途断了：进度在 `decrypting.json`，下次接着做。另一台设备同时在转：后到的拿到 `head_moved`，把对方新加的 commit 也复制上再换；对方已经换完则直接用对方的结果（`decrypted_at` 已在，返回 head）。两台设备各自同时有改动：照常的冲突处理，合并或另存，不丢。
5. 本机的同步状态（`State.commit`）指到复制后的对应 commit，转完后的第一次同步不会把全部文件当成改动。

旧应用的判断在服务端（`ops.oldApps`）：每个会话记下它最近说的协议（`sessions.protocol`，迁移 0009；会加密的 0.2.7–0.2.13 记 3，原地更新后变 4），没记过的看 `app_version`。`GET /v1/me/old-apps` 给客户端问（10 分钟缓存），`/decrypt` 在有旧应用时回 409 `old_apps`，除非 `force`（恢复码）。账号里有转过的库以后（`ops.retired`），旧应用新建加密库、给明文库放密钥、`/encrypt` 都回 426。

协议：`PROTOCOL = 4`。`decrypted_at` 不空的库拒绝协议 < 4 的写和读 head（426），只留 `GET /v1/libraries/:id`（旧版本能显示文件夹）和 `GET /v1/libraries/:id/keys`（见上，旧版本才看得到「请更新」）。`/v1/keys/*` 和 `E2EE` 变量为还没更新的旧版本保留，新客户端不再调用；`/encrypt` 拒绝已转过的库。网页新客户端（webapp 的 `packages/backend-web/src/cloud.ts`）写死了 `PROTOCOL = 3`：0.2.14 发出、开始有库转换之前，它要先改成 4，否则转过的库它读不了（426）。

## 3. 代码里留下的

只读解密：`e2ee::{envelope, keys, crypto}`、`e2ee::account` 的 `unlock` / `open_held` / `Unlocked`（只读）、`recovery::RecoveryKey::parse`、`Home::{unlocked, unlock_with_code, keys_no_longer_needed}`、`Escrow::{get, remove}`、`decrypt_folder`。造加密库的函数（setup、recover、new_library、encrypt_folder 等）只在测试和 `e2ee-fixtures` 特性下编译，给迁移测试用。删掉的：配对（spake2）、恢复密码（argon2、zxcvbn）、设备管理、加入请求、扫码（iOS / Android 相机）、全部加密界面和文案。

## 4. 遗留：E2EE 兼容层

不按旧版本占比自动下线（用户 12-18）：以后由用户挑一个版本整体清掉。清的时候删：

- 客户端：第 3 节全部只读解密和加密同步（`e2ee/`、`client.rs` 的 vault 编解码和 `seal_copy*`、`local.rs` 的 `decrypt_folder`、`unlocked`/`unlock_with_code`/`old_apps`/`may_convert`/`keys_no_longer_needed`、`Config.encrypted`/`plaintext_since`、`Escrow`、`Phase::Converting`、`Reason::Locked` 的这一用法）、`e2ee-fixtures`、恢复码对话框（`src/cloud/{e2ee.rs,ui/e2ee.rs}`）、网页 worker 的 `quiet-keys` IndexedDB、`quiet sync enter-code`、相关测试和译文。
- 服务端：`/v1/keys/*`、`/encrypt`、`/decrypt`、`/v1/me/old-apps`、`E2EE` 变量、`library_keys` 等 0007 的表、`sessions.protocol`、`seals` 判断、`enc = 'x1'` 的分支。
- 之前先查正式环境：`SELECT count(*) FROM libraries WHERE enc != 'none'`，还有的话由用户决定（只读导出给本人，或保留兼容层）。

## 5. 验收

见 Quiet 文档「Quiet Notes/审核/移除端到端加密方案 · 0.2.14 · 12-18」末尾：staging 上 0.2.13 加密、0.2.14 迁移、中途断网、两台同时、冲突、网页、0.2.13 收到「请更新」。自动化的部分：`local_tests.rs` 的迁移测试、`crates/web-sync` 的恢复码测试、`cloud/test/e2ee.test.ts` 的服务端测试、`crates/core/tests/cloud_decrypt_staging.rs`（对部署的服务跑）。
