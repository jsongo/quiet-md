// The privacy policy and terms of service (docs/design/cloud-sync.md §11).
// The privacy policy is final (encryption in transit and at rest — 传输加密和存储加密 — the TLS versions checked in
// Cloudflare 12-18: quiet.md's edge minimum raised from 1.0 to TLS 1.2, TLS 1.3 on, openssl's 1.1 refused with
// protocol_version; the apps' rustls speaks 1.2 and 1.3 only; the
// encryption of 0.2.8–0.2.13 retired in 0.2.14: docs/design/cloud-e2ee-removal.md); the terms are still a draft:
// their wording needs the maintainer's review, contact addresses included.

export const UPDATED = "18 December 2026";

export const PRIVACY = `
<p class="muted"><a href="#en">English</a> · <a href="#zh">中文</a></p>
<section id="en" lang="en">
<p>Quiet is a note app that keeps your notes as files on your computer. Quiet sync is an optional service that keeps the folders you choose the same on all your devices. This policy covers Quiet sync and this website (app.quiet.md). Using Quiet without signing in sends nothing to us.</p>

<h2>How your files are protected</h2>
<p>Quiet sync protects your folders with encryption in transit and encryption at rest.</p>
<ul>
  <li><strong>Encryption in transit:</strong> everything between your devices and the service (api.quiet.md, app.quiet.md) travels over HTTPS. The service accepts only TLS 1.2 and above (TLS 1.3 where your device supports it), and the Quiet apps connect only with TLS 1.2 or TLS 1.3.</li>
  <li><strong>Encryption at rest:</strong> your files are stored in Cloudflare R2, your account and the folders' index in Cloudflare D1, and each folder's history in Cloudflare Durable Objects, all encrypted on disk by Cloudflare (AES-256).</li>
</ul>
<p>The service can read what you sync: that is what lets it export your folders, show their history on the web and keep them for you if you lose every device. We look at your files' contents only when you ask us to (for example, to help with a problem you report) or when the law requires it.</p>
<ul>
  <li><strong>Folders encrypted by Quiet 0.2.8 to 0.2.13</strong> stay as they are while any of your devices still runs one of those versions, so they keep syncing. Once all your devices are updated, a device that can open them makes them ordinary cloud folders the next time it syncs (or when you enter their recovery code): every version is copied as it was, and the encrypted copies are deleted from the service right away and from our backups within 35 days. The keys your devices kept, and any copy in iCloud Keychain or Google's Block Store, are deleted 35 days after the last of your folders has been converted.</li>
  <li><strong>On a new device</strong> your folders come down as soon as you sign in; nothing else is needed.</li>
</ul>

<h2>What we collect</h2>
<ul>
  <li><strong>Your sign-in:</strong> your email address and, when you sign in with Google or Apple, the name and profile picture they share. We never receive your Google or Apple password.</li>
  <li><strong>The folders you choose to sync:</strong> their files, names and every earlier version, protected as above.</li>
  <li><strong>Your devices:</strong> each device's platform, Quiet version and when it last synced.</li>
  <li><strong>Usage:</strong> how much space your account uses, and counts of requests used to protect the service from abuse.</li>
  <li><strong>Account events:</strong> sign-ins, exports, restores and deletions, with the time. These never contain your files' contents or names.</li>
</ul>

<h2>What we use it for</h2>
<p>Only to sync your folders between your devices, to show you your account, to keep the service running and safe, and to answer you when you write to us. We don't sell your data, we don't show ads, and we don't use your files to train AI models or for any other purpose.</p>

<h2>Where it is stored</h2>
<p>On Cloudflare's network (Workers, Durable Objects, D1 and R2), which may store and serve data in several countries. Everything is encrypted in transit and at rest, as above. On the web, a browser keeps a copy of your synced folders in its own storage; signing out removes it.</p>

<h2>How long we keep it</h2>
<ul>
  <li>Every version of your files from the last 30 days; from 30 days to a year, one version per hour; beyond a year, one per day.</li>
  <li>A folder you delete can be brought back for 30 days, then it is removed for good.</li>
  <li>When you delete your account, your sessions end at once and all your data is deleted within 24 hours. Copies in our backups expire within 35 days. We keep only a record that an account with that internal id was deleted, and when.</li>
  <li>An export is kept for 24 hours, then removed.</li>
</ul>

<h2>Who else is involved</h2>
<ul>
  <li><strong>Cloudflare</strong> hosts the service and this website.</li>
  <li><strong>Google</strong> and <strong>Apple</strong> handle signing in when you choose them. Their own privacy policies cover what they do.</li>
</ul>
<p>We share nothing else with anyone, unless the law requires it.</p>

<h2>Your choices</h2>
<ul>
  <li><strong>Export:</strong> download your folders as a zip from Settings › Sync in <a href="/?settings=sync">Quiet</a>.</li>
  <li><strong>Sign a device out</strong> in Settings › Sync; it stops syncing at once.</li>
  <li><strong>Delete</strong> a folder, or your whole account and all its data, from the same page.</li>
  <li><strong>Stop syncing</strong> at any time in Quiet's settings; the files on your computer stay.</li>
</ul>

<h2>Contact</h2>
<p>Questions or requests about your data: <a href="mailto:privacy@quiet.md">privacy@quiet.md</a>. If we change this policy in a way that matters, we will tell you in the app before the change takes effect.</p>
<p class="muted">Last updated ${UPDATED}.</p>
</section>

<section id="zh" lang="zh-CN">
<h1>隐私政策</h1>
<p>Quiet 是一款把笔记作为文件存在你电脑上的笔记应用。Quiet 同步是一项可选服务，让你选中的文件夹在你所有设备上保持一致。本政策适用于 Quiet 同步和本网站（app.quiet.md）。不登录使用 Quiet 时，不会向我们发送任何内容。</p>

<h2>文件怎么保护</h2>
<p>Quiet 同步用传输加密和存储加密保护你的文件夹。</p>
<ul>
  <li><strong>传输加密：</strong>你的设备和服务器（api.quiet.md、app.quiet.md）之间的所有数据都经 HTTPS 传输。服务器只接受 TLS 1.2 及以上（设备支持时用 TLS 1.3），Quiet 应用也只用 TLS 1.2 或 TLS 1.3 连接。</li>
  <li><strong>存储加密：</strong>文件存在 Cloudflare R2，账号和文件夹索引存在 Cloudflare D1，每个文件夹的历史存在 Cloudflare Durable Objects，三者都由 Cloudflare 在磁盘上加密存储（AES-256）。</li>
</ul>
<p>服务器能读取你同步的内容，所以才能导出你的文件夹、在网页上显示历史版本，并在你所有设备都丢了时替你保管。只有你要求时（比如帮你排查你报告的问题），或法律要求时，我们才会查看文件内容。</p>
<ul>
  <li><strong>Quiet 0.2.8 到 0.2.13 加密过的文件夹</strong>：只要你还有设备在用这几个版本，它们就保持原样，照常同步。所有设备都更新之后，能打开它的设备下次同步时（或你输入它的恢复码时）会把它转成普通的云端文件夹：每个版本原样复制，加密的副本立即从服务器删除，备份中的在 35 天内过期。所有文件夹都转完 35 天后，设备上保存的密钥，以及 iCloud 钥匙串或 Google Block Store 里的副本，都会删除。</li>
  <li><strong>新设备</strong>登录后文件夹就会下载下来，不需要别的步骤。</li>
</ul>

<h2>我们收集什么</h2>
<ul>
  <li><strong>登录信息：</strong>你的邮箱；用 Google 或 Apple 登录时，还有它们提供的名字和头像。我们不会收到你的 Google 或 Apple 密码。</li>
  <li><strong>你选择同步的文件夹：</strong>文件、文件名和所有历史版本，按上文保护。</li>
  <li><strong>你的设备：</strong>每台设备的平台、Quiet 版本和上次同步时间。</li>
  <li><strong>用量：</strong>账号占用的空间，以及用于防止滥用的请求计数。</li>
  <li><strong>账号事件：</strong>登录、导出、恢复和删除及其时间，不包含文件内容或文件名。</li>
</ul>

<h2>用途</h2>
<p>只用于在你的设备之间同步文件夹、展示你的账号、维持服务运行和安全，以及回复你的来信。我们不出售数据、不投放广告，不用你的文件训练 AI 模型，也不作任何其他用途。</p>

<h2>存储位置</h2>
<p>存放在 Cloudflare 的网络上（Workers、Durable Objects、D1 和 R2），可能在多个国家存储和提供数据。传输和存储都加密，见上文。在网页上，浏览器会在自己的存储里保留一份同步的文件夹；退出登录即删除。</p>

<h2>保存多久</h2>
<ul>
  <li>最近 30 天的每个版本；30 天到一年，每小时保留一个版本；一年以上，每天一个。</li>
  <li>删除的文件夹 30 天内可以恢复，之后永久删除。</li>
  <li>删除账号时，所有会话立即结束，数据在 24 小时内删除，备份中的副本在 35 天内过期。我们只保留「某个内部 id 的账号已于何时删除」的记录。</li>
  <li>导出文件保留 24 小时后删除。</li>
</ul>

<h2>涉及的第三方</h2>
<ul>
  <li><strong>Cloudflare</strong> 托管服务和本网站。</li>
  <li><strong>Google</strong> 和 <strong>Apple</strong> 在你选择时负责登录。它们的行为由它们自己的隐私政策约束。</li>
</ul>
<p>除非法律要求，我们不与任何人分享任何其他内容。</p>

<h2>你的选择</h2>
<ul>
  <li><strong>导出：</strong>在 <a href="/?settings=sync">Quiet</a> 的「设置 › 同步」中把文件夹下载为 zip。</li>
  <li><strong>退出设备：</strong>在「设置 › 同步」中让某台设备退出登录，它立即停止同步。</li>
  <li><strong>删除</strong>某个文件夹，或整个账号及其所有数据，也在同一页面。</li>
  <li><strong>随时停止同步</strong>：在 Quiet 的设置中关闭，电脑上的文件保留。</li>
</ul>

<h2>联系</h2>
<p>关于你的数据的问题或请求：<a href="mailto:privacy@quiet.md">privacy@quiet.md</a>。如果本政策有重要变化，我们会在变化生效前在应用内告知。</p>
<p class="muted">最后更新：2026 年 12 月 18 日。</p>
</section>
`;

export const TERMS = `
<p class="note warn">Draft for review. These terms will be final before Quiet sync leaves its closed beta.</p>
<p>These terms apply to Quiet sync, the optional service that syncs your Quiet folders between your devices, and to this website. By signing in you agree to them. The Quiet app itself is open-source software under its own license.</p>

<h2>A beta</h2>
<p>Quiet sync is in beta and free. It may change, be unavailable at times, or lose data; keep the copies Quiet leaves on your computers, and export what matters. We provide it "as is", without warranties of any kind, as far as the law allows. Each account gets 2 GB of space, including older versions, and the limits shown in the app.</p>

<h2>Your content</h2>
<p>Your files remain yours. You give us only the permission needed to store, copy and send them to your devices so the service works. You are responsible for what you store and for having the right to store it.</p>

<h2>What you may not do</h2>
<ul>
  <li>Break the law or infringe others' rights with the service, including storing material that is illegal to possess.</li>
  <li>Use it to distribute files to others, as a file host or a content delivery network.</li>
  <li>Attack, overload, probe or work around the limits of the service, or access accounts that aren't yours.</li>
  <li>Create accounts automatically or in bulk.</li>
</ul>
<p>We may suspend or close an account that breaks these rules or puts the service or others at risk. When we can, we tell you first and give you the chance to export your data.</p>

<h2>Ending</h2>
<p>You can stop using the service and delete your account at any time from Settings › Sync in <a href="/?settings=sync">Quiet</a> (on your computer or on the web). If we ever shut the service down, we will give at least 60 days' notice so you can export everything.</p>

<h2>Liability</h2>
<p>As far as the law allows, we are not liable for indirect or consequential damages or for lost data, and our total liability is limited to the amount you paid us for the service in the past twelve months (nothing, during the free beta). Nothing in these terms limits rights you have under laws that can't be waived.</p>

<h2>Changes and contact</h2>
<p>We may update these terms; if a change matters, we will tell you in the app before it takes effect. Questions: <a href="mailto:hello@quiet.md">hello@quiet.md</a>. Abuse reports: <a href="mailto:abuse@quiet.md">abuse@quiet.md</a>.</p>
<p class="muted">Last updated ${UPDATED}.</p>
`;
