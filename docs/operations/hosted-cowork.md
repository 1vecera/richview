# Hosted Cowork: author access

This runbook applies after the hosted Cowork server has been deployed and its operator has approved an access request. The server is not live merely because this file exists. The operator can see and administer all reports. Keep the service/admin credential private; never give it to an author.

## Issue access

- The visitor requests access by emailing the contact listed at `https://richview.ai/impressum`. Confirm who they are and agree a secure channel for credentials. Email is the request address, not a place to paste a token.
- Sign in to the Cowork app as an administrator over HTTPS and open **People and roles**. Select **Invite people**, enter the person’s email with the **author** role and select **Create invitation link**. Deliver the link over the agreed secure channel. It works once within 24 hours, and the author chooses their own name and password with it. The password lets the author sign in to read, manage and share their private reports.
- The author signs in, opens **CLI tokens**, names a token and selects **Create token**. The server shows the secret once and stores only its digest. They never copy it into an issue, log, terminal transcript or report.
- Tell the author to set `RICHVIEW_SERVER=https://app.richview.ai` and `RICHVIEW_TOKEN` to their token in their own shell or MCP host environment. They can use `richview publish <report>`. A new report is private by default; sign in to the app to share it when desired.

## Revoke access

- In **People and roles**, open the person’s menu and select **Revoke CLI token** for the token’s name. To suspend the person and all their tokens and sessions, select **Disable**. Check the result in the people list and audit trail.
- Ask the author to remove the old token from their environment. If access is still needed, they create a new token under **CLI tokens**. Do not delete the user merely to revoke one token: deleting a user transfers report ownership to the service account.

Hosted deployment, backups, quotas, incident response and delivery channels need their own verified plan and approval before launch.
