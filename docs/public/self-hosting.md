---
title: Run your own Cowork server
description: Run Cowork for one organization with local accounts, optional single sign-on and a persistent report library.
styles: [scientific]
---

RichView Cowork gives your team a report library, a browser editor and links to individual report versions. The administrator creates accounts, assigns roles and reads the audit trail. Reports start private. An owner can share one with named colleagues, the organization or anyone with the link.

## Try it locally

With [RichView installed](https://richview.ai/docs/install), run `richview server --data-dir ./cowork-data`. Open the one-time setup link printed in the server terminal, enter your organization’s name, your name and your email, and choose a password of at least 12 characters. Sign in and select **New report**. Edit the starter and save a version. Open **Sharing and versions** from its library menu to change who can read it. Restarting before setup gives you a fresh link. Once the administrator exists, restarting uses the saved accounts.

Open **People and roles** and select **Invite people**. Enter a colleague’s email, choose a role and select **Create invitation link**. Copy the link and send it privately to them. They have 24 hours to open it and choose their own name and password. Open invitations are listed under the people, where each one’s menu withdraws it or makes a new link that replaces the one you sent. With an operator-configured mail transport, you can also select **Email the invitation**.

A reader can open shared reports. An author can also create reports. An administrator can manage accounts and report access. To share privately, have the colleague accept their invitation first, then enter their email on the report’s sharing page and give them viewer or editor access. Send them the report link.

Each person’s menu changes their role, disables or removes them and revokes one of their CLI tokens. Nobody sets a password for someone else. For a colleague who can no longer sign in, select **Send a new sign-in link** and send them the link. They choose a new password within 24 hours, and their sessions and CLI tokens end when they save it. Until then nothing of theirs changes.

## Build and run the container

From the repository root on a machine with Docker, build the image and start it with a persistent volume. The build compiles the server, SQL worker and browser editor from the checkout.

```sh
docker build -t richview-cowork:local .
docker volume create cowork-data
docker run --name cowork --mount source=cowork-data,target=/data \
  -p 127.0.0.1:8080:8080 -p 127.0.0.1:8081:8081 richview-cowork:local
```

The setup link opens the app on `http://127.0.0.1:8080`. Reports open on `http://localhost:8081`. Each listener also answers `GET /health`. Limit access to the container console and its logs to administrators. The first-start link grants control of the server.

## Server settings

| Flag | Environment | Purpose |
| --- | --- | --- |
| `--data-dir` | `RICHVIEW_DATA_DIR` | Directory for accounts, permissions, audit and report versions. The image uses `/data`. |
| `--bind` | `RICHVIEW_BIND` | Listener address. The binary defaults to loopback. The container listens on all interfaces inside its network. |
| `--port`, `--report-port` | `PORT`, `RICHVIEW_REPORT_PORT` | App and report listener ports. Defaults are 8080 and the next port. |
| `--public-url`, `--report-origin` | `RICHVIEW_PUBLIC_URL`, `RICHVIEW_REPORT_ORIGIN` | The browser-facing origins. Set both when using a reverse proxy. Each needs its own hostname so cookies stay separate. |
| `--quota-bytes` | `RICHVIEW_QUOTA_BYTES` | Limit on stored report bytes. |
| `--default-visibility` | `RICHVIEW_DEFAULT_VISIBILITY` | Initial report visibility, one of `private` (default), `org` or `public`. |
| `--token` | `RICHVIEW_TOKEN` | Optional server-wide service credential. For individual publishing, use **CLI tokens** or sign in with `richview login`. |
| `--oidc-issuer`, `--oidc-client-id`, `--oidc-client-secret` | `RICHVIEW_OIDC_ISSUER`, `RICHVIEW_OIDC_CLIENT_ID`, `RICHVIEW_OIDC_CLIENT_SECRET` | Enable organization single sign-on. Supply the secret through the environment. |

Invitations normally travel by a link you copy. To send them from your own mail server, set `RICHVIEW_SMTP_HOST`, `RICHVIEW_SMTP_PORT`, `RICHVIEW_SMTP_USER`, `RICHVIEW_SMTP_PASSWORD` and `RICHVIEW_MAIL_FROM`. For local testing, `--mail-outbox DIRECTORY` saves messages privately on the server.

The server also accepts an initial `--admin-email` (`RICHVIEW_ADMIN_EMAIL`) with `RICHVIEW_ADMIN_PASSWORD` for automated setup on an empty volume. Run `richview server --help` for the full command reference.

## Connect organization sign-in

Register a web application with your OpenID Connect provider. Register the exact redirect URI `https://cowork.example.org/oidc/callback`. Set the issuer, client ID and secret on the server and restart it. For Microsoft Entra ID, use your tenant’s issuer, `https://login.microsoftonline.com/<tenant-id>/v2.0`. For Google, use `https://accounts.google.com`. [Microsoft Entra configuration](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc) · [Google configuration](https://developers.google.com/identity/openid-connect/openid-connect)

Each colleague first signs in with their local account, opens **Account** and chooses **Connect organization sign-in**. After connecting, they can select **Sign in with your organization** on the sign-in page. Cowork remembers the issuer and the provider’s stable account identifier. The administrator still controls the colleague’s role and can disable access.

## Run on a VM

On AWS, start one Linux EC2 instance, attach an EBS data volume in its Availability Zone and mount it persistently at `/srv/cowork`. On Azure, attach a managed data disk to one Linux VM and mount it at the same path. Create `/srv/cowork/data` on the mounted volume and give UID and GID 10001 write access. [Mount an EBS volume](https://docs.aws.amazon.com/ebs/latest/userguide/ebs-using-volumes.html) · [Attach an Azure data disk](https://learn.microsoft.com/en-us/azure/virtual-machines/linux/attach-disk-portal)

Use a TLS reverse proxy on the VM. Point two DNS names at the proxy, allow HTTPS through the cloud firewall and keep both container ports on loopback. The app’s proxy must overwrite `X-Real-IP` with the caller’s address. Cowork counts `richview login` attempts by that header, and without it every caller shares one limit. For example, this Caddyfile routes the app and reports separately.

```text
cowork.example.org {
    reverse_proxy 127.0.0.1:8080 {
        header_up X-Real-IP {remote_host}
    }
}
reports.example.org {
    reverse_proxy 127.0.0.1:8081
}
```

Start the locally built image after the disk is mounted.

```sh
docker run -d --name cowork --restart unless-stopped \
  --mount type=bind,src=/srv/cowork/data,dst=/data \
  -p 127.0.0.1:8080:8080 -p 127.0.0.1:8081:8081 \
  -e RICHVIEW_PUBLIC_URL=https://cowork.example.org \
  -e RICHVIEW_REPORT_ORIGIN=https://reports.example.org richview-cowork:local
```

Read the initial setup link with `docker logs cowork`. For a consistent backup, stop the container, snapshot the entire data volume, then restart it. To restore, start the same release with the restored volume mounted at `/data`. For an upgrade, back up first, stop the old container and start the new image with the same volume and origins.
