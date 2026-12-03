//! Console setup, private invitations and one-time sign-in links of one self-hosted organization.
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct LocalInvitation {
    digest: String,
    email: String,
    role: OrgRole,
    inviter: String,
    pub(super) expires: u64,
    /// The person a sign-in link lets choose a new password. An invitation to join names nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    person: Option<String>,
}

pub(super) enum Enrollment<'a> {
    Direct,
    Setup(&'a str),
    Invitation(&'a str),
}

impl LocalInvitation {
    /// Not expired, and made by someone who is still an administrator.
    fn open(&self, state: &State) -> bool {
        self.expires > now()
            && state.users.iter().any(|record| {
                record.user.id == self.inviter
                    && !record.user.disabled
                    && matches!(record.user.role, OrgRole::Admin | OrgRole::Owner)
            })
    }

    pub(super) fn current(&self, state: &State, key: &str) -> bool {
        self.digest == key && self.open(state)
    }
}

/// The administrator making a change to the people of a single server.
fn administrator(who: &Principal) -> Result<&User, AccessError> {
    match who {
        Principal::User(sender)
            if sender.token_org.is_none()
                && matches!(sender.role, OrgRole::Owner | OrgRole::Admin) =>
        {
            Ok(sender)
        }
        _ => Err(AccessError::Credentials),
    }
}

impl Enrollment<'_> {
    pub(super) fn apply(
        self,
        state: &mut State,
        email: &str,
        role: OrgRole,
    ) -> Result<(), AccessError> {
        match self {
            Self::Direct => {}
            Self::Setup(name) => {
                if !state.users.is_empty() {
                    return Err(AccessError::NotFound);
                }
                state
                    .organizations
                    .iter_mut()
                    .find(|org| org.id == "default")
                    .ok_or(AccessError::NotFound)?
                    .name = name.to_owned();
            }
            Self::Invitation(key) => {
                let position = state
                    .local_invitations
                    .iter()
                    .position(|invite| {
                        invite.current(state, key)
                            && invite.person.is_none()
                            && invite.email == email
                            && invite.role == role
                    })
                    .ok_or(AccessError::NotFound)?;
                state.local_invitations.remove(position);
            }
        }
        Ok(())
    }
}

impl Access {
    pub(crate) fn invite_local(
        &self,
        caller: impl FnOnce() -> Principal,
        email: &str,
        role: OrgRole,
    ) -> Result<String, AccessError> {
        let email = crate::email::normalize(email)
            .ok_or_else(|| AccessError::Invalid("Enter a valid email address.".into()))?;
        if self.is_hosted() || matches!(role, OrgRole::Owner) {
            return Err(AccessError::NotFound);
        }
        let token = random_text(32)?;
        self.with_caller(caller, |state, who| {
            let sender = administrator(who)?;
            if state
                .users
                .iter()
                .any(|record| record.user.email.eq_ignore_ascii_case(&email))
            {
                return Err(AccessError::Invalid(
                    "This person already has an account.".into(),
                ));
            }
            let at = now();
            state
                .local_invitations
                .retain(|invite| invite.expires > at && invite.email != email);
            if state.local_invitations.len() >= 1024 {
                return Err(AccessError::Throttled);
            }
            state.local_invitations.push(LocalInvitation {
                digest: digest(&token),
                email,
                role,
                inviter: sender.id.clone(),
                expires: at + 86400,
                person: None,
            });
            Ok(())
        })?;
        Ok(token)
    }

    /// The invitations nobody has accepted yet, soonest to expire first: the email, the role
    /// and the seconds left.
    pub(crate) fn open_local_invitations(&self) -> Vec<(String, OrgRole, u64)> {
        let at = now();
        let mut open = self.read(|state| {
            state
                .local_invitations
                .iter()
                .filter(|invite| invite.person.is_none() && invite.open(state))
                .map(|invite| {
                    (
                        invite.email.clone(),
                        invite.role,
                        invite.expires.saturating_sub(at),
                    )
                })
                .collect::<Vec<_>>()
        });
        open.sort_by_key(|(_, _, left)| *left);
        open
    }

    /// End an invitation before anyone accepts it.
    pub(crate) fn withdraw_local_invitation(
        &self,
        caller: impl FnOnce() -> Principal,
        email: &str,
    ) -> Result<(), AccessError> {
        let email = crate::email::normalize(email).ok_or(AccessError::NotFound)?;
        self.with_caller(caller, |state, who| {
            administrator(who)?;
            let before = state.local_invitations.len();
            state
                .local_invitations
                .retain(|invite| invite.person.is_some() || invite.email != email);
            if state.local_invitations.len() == before {
                return Err(AccessError::NotFound);
            }
            Ok(())
        })
    }

    /// The name the single organization was given at setup. `None` on a server set up before
    /// organizations were named, which still carries the placeholder.
    pub(crate) fn single_organization_name(&self) -> Option<String> {
        self.read(|state| {
            state
                .organizations
                .iter()
                .find(|org| org.id == "default" && org.name != "Default")
                .map(|org| org.name.clone())
        })
    }

    pub(crate) fn local_invitation(&self, token: &str) -> Option<(String, OrgRole)> {
        let key = digest(token);
        self.read(|state| {
            state
                .local_invitations
                .iter()
                .find(|invite| invite.current(state, &key) && invite.person.is_none())
                .map(|invite| (invite.email.clone(), invite.role))
        })
    }

    pub(crate) async fn accept_local_invitation(
        &self,
        token: String,
        name: String,
        password: String,
    ) -> Result<User, AccessError> {
        let (email, role) = self.local_invitation(&token).ok_or(AccessError::NotFound)?;
        let permit = self
            .registration_workers
            .clone()
            .try_acquire_owned()
            .map_err(|_| AccessError::Throttled)?;
        let access = self.clone();
        tokio::task::spawn_blocking(move || {
            let _held = permit;
            access.create_local_user(
                &name,
                &email,
                role,
                Some(&password),
                Enrollment::Invitation(&digest(&token)),
            )
        })
        .await
        .map_err(|_| AccessError::Storage("Could not create the account.".into()))?
    }

    /// A one-time link with which a person who cannot sign in chooses a new password. An
    /// administrator creates it and never learns the password. A newer link replaces an older one.
    pub(crate) fn sign_in_link(
        &self,
        caller: impl FnOnce() -> Principal,
        person: &str,
    ) -> Result<(String, User), AccessError> {
        if self.is_hosted() {
            return Err(AccessError::NotFound);
        }
        let token = random_text(32)?;
        let user = self.with_caller(caller, |state, who| {
            let sender = administrator(who)?;
            let user = state
                .users
                .iter()
                .find(|record| record.user.id == person)
                .map(|record| record.user.clone())
                .ok_or(AccessError::NotFound)?;
            if user.disabled {
                return Err(AccessError::Invalid(
                    "Enable this person before sending a sign-in link.".into(),
                ));
            }
            let at = now();
            state
                .local_invitations
                .retain(|invite| invite.expires > at && invite.person.as_deref() != Some(person));
            if state.local_invitations.len() >= 1024 {
                return Err(AccessError::Throttled);
            }
            state.local_invitations.push(LocalInvitation {
                digest: digest(&token),
                email: user.email.clone(),
                role: user.role,
                inviter: sender.id.clone(),
                expires: at + 86400,
                person: Some(user.id.clone()),
            });
            Ok(user)
        })?;
        Ok((token, user))
    }

    /// The email of the person a current sign-in link is for.
    pub(crate) fn sign_in_link_email(&self, token: &str) -> Option<String> {
        let key = digest(token);
        self.read(|state| {
            state
                .local_invitations
                .iter()
                .find(|invite| invite.current(state, &key) && invite.person.is_some())
                .map(|invite| invite.email.clone())
        })
    }

    /// Set the password the person chose. Only now do the link, the person's sessions and their
    /// CLI tokens end: until the link is used, everything they have keeps working.
    pub(crate) async fn use_sign_in_link(
        &self,
        token: String,
        password: String,
    ) -> Result<User, AccessError> {
        self.sign_in_link_email(&token)
            .ok_or(AccessError::NotFound)?;
        let permit = self
            .registration_workers
            .clone()
            .try_acquire_owned()
            .map_err(|_| AccessError::Throttled)?;
        let access = self.clone();
        tokio::task::spawn_blocking(move || {
            let _held = permit;
            let hash = new_password_hash(&password)?;
            let key = digest(&token);
            access.with(|state| {
                let position = state
                    .local_invitations
                    .iter()
                    .position(|invite| invite.current(state, &key) && invite.person.is_some())
                    .ok_or(AccessError::NotFound)?;
                let person = state.local_invitations[position]
                    .person
                    .clone()
                    .ok_or(AccessError::NotFound)?;
                let record = state
                    .users
                    .iter_mut()
                    .find(|record| record.user.id == person && !record.user.disabled)
                    .ok_or(AccessError::NotFound)?;
                record.password = Some(hash);
                record.tokens.clear();
                let user = record.user.clone();
                state.local_invitations.remove(position);
                state.sessions.retain(|session| session.user != person);
                state.end_pending_approvals(&person);
                Ok(user)
            })
        })
        .await
        .map_err(|_| AccessError::Storage("Could not save the password.".into()))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_invitee_chooses_a_password_and_only_the_latest_link_works_once() {
        let dir = tempfile::tempdir().unwrap();
        let open = || Access::open(dir.path(), Visibility::Private, None).unwrap();
        let access = open();
        let admin = access
            .create_user(
                "Morgan",
                "morgan@example.test",
                OrgRole::Admin,
                Some("local admin password"),
            )
            .unwrap();
        let invite = || {
            access
                .invite_local(
                    || Principal::User(admin.clone()),
                    "Alex@example.test",
                    OrgRole::Reader,
                )
                .unwrap()
        };
        let first = invite();
        let second = invite();
        assert!(access.local_invitation(&first).is_none());
        assert_eq!(access.users().len(), 1);
        drop(access);
        let access = open();
        assert_eq!(access.local_invitation(&second).unwrap().1, OrgRole::Reader);
        assert!(
            !std::fs::read_to_string(dir.path().join(".access/state.json"))
                .unwrap()
                .contains(&second)
        );
        let join = |password: &str| {
            access.accept_local_invitation(second.clone(), "Alex".into(), password.to_owned())
        };
        assert!(join("short").await.is_err());
        let user = join("my own example password").await.unwrap();
        assert_eq!(user.role, OrgRole::Reader);
        access
            .sign_in("alex@example.test", "my own example password")
            .unwrap();
        assert!(join("some other password").await.is_err());
    }

    #[test]
    fn an_administrator_sees_open_invitations_and_withdraws_one() {
        let dir = tempfile::tempdir().unwrap();
        let access = Access::open(dir.path(), Visibility::Private, None).unwrap();
        let person = |name: &str, role| {
            access
                .create_user(
                    name,
                    &format!("{name}@example.test"),
                    role,
                    Some("local test password"),
                )
                .unwrap()
        };
        let admin = person("morgan", OrgRole::Admin);
        let reader = person("alex", OrgRole::Reader);
        let by = |sender: &User| {
            let sender = sender.clone();
            move || Principal::User(sender)
        };
        let token = access
            .invite_local(by(&admin), "New@example.test", OrgRole::Author)
            .unwrap();
        // A sign-in link is not an invitation and is not listed as one.
        access.sign_in_link(by(&admin), &reader.id).unwrap();
        let open = access.open_local_invitations();
        assert_eq!(open.len(), 1);
        assert_eq!(
            (open[0].0.as_str(), open[0].1),
            ("new@example.test", OrgRole::Author)
        );
        assert!(open[0].2 > 86_000 && open[0].2 <= 86_400);
        assert!(
            access
                .withdraw_local_invitation(by(&reader), "new@example.test")
                .is_err()
        );
        access
            .withdraw_local_invitation(by(&admin), "new@example.test")
            .unwrap();
        assert!(access.open_local_invitations().is_empty());
        assert!(access.local_invitation(&token).is_none());
        assert!(
            access
                .withdraw_local_invitation(by(&admin), "new@example.test")
                .is_err()
        );
    }

    #[tokio::test]
    async fn a_sign_in_link_lets_its_person_choose_a_new_password_once() {
        let dir = tempfile::tempdir().unwrap();
        let access = Access::open(dir.path(), Visibility::Private, None).unwrap();
        let person = |name: &str, role| {
            access
                .create_user(
                    name,
                    &format!("{name}@example.test"),
                    role,
                    Some("the first password"),
                )
                .unwrap()
        };
        let admin = person("morgan", OrgRole::Admin);
        let reader = person("alex", OrgRole::Reader);
        let link = |sender: &User, id: &str| {
            let sender = sender.clone();
            access.sign_in_link(|| Principal::User(sender), id)
        };
        // Only an administrator creates one, for a person who exists and may sign in.
        assert!(link(&reader, &admin.id).is_err());
        assert!(link(&admin, "nobody").is_err());
        let (first, _) = link(&admin, &reader.id).unwrap();
        let (second, user) = link(&admin, &reader.id).unwrap();
        assert_eq!(user.id, reader.id);
        assert!(access.sign_in_link_email(&first).is_none());
        assert_eq!(
            access.sign_in_link_email(&second).as_deref(),
            Some("alex@example.test")
        );
        // It is not an invitation: it creates no account and keeps the person's role.
        assert!(access.local_invitation(&second).is_none());
        assert!(
            access
                .accept_local_invitation(second.clone(), "Other".into(), "another password".into())
                .await
                .is_err()
        );
        // Until the person uses the link, their session and CLI token keep working.
        let (session, _) = access
            .sign_in("alex@example.test", "the first password")
            .unwrap();
        access.create_token(&reader.id, "laptop").unwrap();
        assert!(matches!(
            access.authenticate(None, Some(session.as_str())),
            Principal::User(_)
        ));
        assert_eq!(access.tokens(&reader.id).len(), 1);
        let choose = |password: &str| access.use_sign_in_link(second.clone(), password.to_owned());
        assert!(choose("short").await.is_err());
        let changed = choose("a password of their own").await.unwrap();
        assert_eq!((&changed.id, changed.role), (&reader.id, OrgRole::Reader));
        assert!(matches!(
            access.authenticate(None, Some(session.as_str())),
            Principal::Anonymous
        ));
        assert!(access.tokens(&reader.id).is_empty());
        assert!(
            access
                .sign_in("alex@example.test", "the first password")
                .is_err()
        );
        access
            .sign_in("alex@example.test", "a password of their own")
            .unwrap();
        assert!(choose("yet another password").await.is_err());
        assert_eq!(access.users().len(), 2);
    }
}
