# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.18.1] - 2027-01-01

### 🐛 Bug Fixes

- *(deps)* Update all non-major dependencies ([#237](https://github.com/Profiidev/centaurus/pull/237))



## [0.18.0] - 2026-12-23

### 🚀 Features

- *(rate-limiter)* Add create_limiter_with for endpoints that need a looser quota

### 🐛 Bug Fixes

- *(setup)* Claim setup atomically and never return the OIDC client secret
- *(oidc)* Check id_token expiry, link accounts only by verified email and harden avatar sync
- *(auth)* Make reset tokens single-use and cap email change code attempts
- *(websocket)* Never block the broadcaster on slow clients and cap sockets per user
- *(auth)* Stop accepting JWTs in the query string and keep tokens out of logs
- *(auth)* Trust forwarded IPs only from proxies, revoke sessions on password change

### 🧪 Testing

- *(db)* Assert SQLite enforces foreign keys on every pooled connection



## [0.17.13] - 2026-12-21

### 🐛 Bug Fixes

- *(db)* Keep the database URL and session tokens out of the logs



## [0.17.12] - 2026-11-26

### 🚀 Features

- *(health)* Let apps add a readiness check to /ready



## [0.17.11] - 2026-11-26

### 🚀 Features

- *(health)* Add /ready readiness endpoint



## [0.17.10] - 2026-11-26

### 🐛 Bug Fixes

- *(metrics)* Bound request metric label cardinality
- *(metrics)* Collapse non-standard HTTP methods into one label value
- Send user agent on all outgoing http requests
- *(deps)* Update rust crate rsa to 0.10.0 [security] ([#208](https://github.com/Profiidev/centaurus/pull/208))



## [0.17.9] - 2026-10-31

### 🚀 Features

- Remove openssl



## [0.17.8] - 2026-10-26

### 🚀 Features

- *(oidc)* Implement retry logic for OIDC initialization with backoff

### 🧪 Testing

- Added testcontainer tests



## [0.17.7] - 2026-10-17

### 🐛 Bug Fixes

- Oidc user info token



## [0.17.6] - 2026-10-17

### 🚀 Features

- Storage client options

### 🐛 Bug Fixes

- Client options order



## [0.17.5] - 2026-10-17

### 🐛 Bug Fixes

- Redirect uri



## [0.17.4] - 2026-09-21

### 🚀 Features

- Added multipart store to storage



## [0.17.3] - 2026-09-21

### 🚀 Features

- Allow access to file storage object store

### 🐛 Bug Fixes

- Disable storage feature per default



## [0.17.2] - 2026-09-14

### 🐛 Bug Fixes

- *(deps)* Update all non-major dependencies ([#171](https://github.com/Profiidev/centaurus/pull/171))
- Request user agent
- Storage deps
- Expose storage path
- Object store http

### 🚜 Refactor

- Use object store

### ⚙️ Miscellaneous Tasks

- Fix code style issues with rustfmt



## [0.17.1] - 2026-08-20

### ⚙️ Miscellaneous Tasks

- Updated tracing subscriber



## [0.17.0] - 2026-08-04

### 🐛 Bug Fixes

- *(deps)* Update all non-major dependencies ([#161](https://github.com/Profiidev/centaurus/pull/161))
- User avatar feature

### 🚜 Refactor

- Better rate limit init
- Updated sea-orm models to new format

### ⚙️ Miscellaneous Tasks

- Updated deps
- Updated sea-orm to v2



## [0.16.3] - 2026-07-03

### 🐛 Bug Fixes

- *(deps)* Update all non-major dependencies ([#151](https://github.com/Profiidev/centaurus/pull/151))

### ⚙️ Miscellaneous Tasks

- Aws correct feature flags



## [0.16.2] - 2026-06-27

### 🚀 Features

- Allow for oidc fast track



## [0.16.1] - 2026-06-26

### 🚀 Features

- Added oidc redirect param for after login redirect

### 🐛 Bug Fixes

- Sanatize redirect to url

### 🧪 Testing

- Added test for oidc redirect param



## [0.16.0] - 2026-06-22

### 🚀 Features

- Made auth generic over token check
- Allow custom claims in jwt claims

### 🐛 Bug Fixes

- Use uuid v7 for db
- Added claims param to auth impl

### 🧪 Testing

- Added generic auth tests



## [0.15.1] - 2026-06-20

### 🐛 Bug Fixes

- Local storage dirs not created when path contains /



## [0.15.0] - 2026-06-18

### 🚀 Features

- Match oidc user by subject and not email
- Sync email and username on oidc login

### 🐛 Bug Fixes

- Always allow admins to change email
- Unused param

### 🧪 Testing

- More test coverage for oidc matching
- Added more tests for oidc data sync

### ⚙️ Miscellaneous Tasks

- Fix code style issues with rustfmt



## [0.14.6] - 2026-06-13

### 🐛 Bug Fixes

- Clippy lints in tests

### 🧪 Testing

- Added baseic tests
- Added endpoint tests
- Added more test coverage

### ⚙️ Miscellaneous Tasks

- Fix code style issues with rustfmt



## [0.14.5] - 2026-06-09

### 🐛 Bug Fixes

- Mail settings



## [0.14.4] - 2026-06-09

### 🐛 Bug Fixes

- Mail endpoint permission
- Avatar content size



## [0.14.3] - 2026-06-08

### 🐛 Bug Fixes

- Hide secrets from user



## [0.14.2] - 2026-06-06

### 🐛 Bug Fixes

- Cors allow
- Cors expose headers



## [0.14.1] - 2026-06-05

### 🐛 Bug Fixes

- Oidc callback error handling
- Pass token errors to frontend



## [0.14.0] - 2026-06-05

### 🚀 Features

- Added pkce to oidc endpoints
- Added setting to toggle oidc pkce



## [0.13.1] - 2026-06-03

### 🐛 Bug Fixes

- Oidc group sync error at setup
- Sso instant redirect env loading



## [0.13.0] - 2026-05-28

### 🚀 Features

- Added is oidc user to user endpoints
- Added oidc group sync
- Added image sync to oidc
- Send permissions update to user on oidc login
- Added oidc convert endpoint
- Added oidc settings endpoints to setup
- Complete setup on initial oidc login
- Added site url to oidc setup endpoint
- Added env var for skipping setup with oidc
- Added option to change admin group name

### 🐛 Bug Fixes

- Feature gate oidc image sync
- Image sync unused
- Added serde default for new fields
- Disable group and image sync per default
- No password reset for oidc users
- Send update for user convertion
- Dont save env config to db
- Env default values
- Enable sso user creation on setup skip
- Add first oidc user to admin group on setup skip

### 🚜 Refactor

- Improved oidc state locking
- Made image sync async to not block login
- Make all config fields optional
- Made oidc init async



## [0.12.2] - 2026-05-26

### 🐛 Bug Fixes

- Oidc scope as string instead of vec



## [0.12.1] - 2026-05-26

### 🚀 Features

- Added init for stderr logging
- Added method for db connection without migration

### 🚜 Refactor

- Log non fatal errors to debug instead of warning



## [0.12.0] - 2026-05-25

### 🚀 Features

- Allow chaning name and users of admin group
- Added settings loading from env
- Moved user avatar to seperate table
- Added new user avatar endpoints
- Added oidc flag to user
- Added field to flag oidc users
- Added file storage
- Added user change email endpoint
- Added self email change endpoints
- Added email state init

### 🐛 Bug Fixes

- Smtp enabled default
- Correct config loading

### 🚜 Refactor

- Moved user avatar to seperate table
- Remove self avatar endpoint

### ⚙️ Miscellaneous Tasks

- Fix code style issues with rustfmt



## [0.11.2] - 2026-05-07

### 🚀 Features

- Added more options for implementing permissions checks
- Added migration from old migrations to centaurus migrations

### 🐛 Bug Fixes

- Migration skip
- Migration names
- Delete old avatar migration
- Move delete migration to separate stmt



## [0.11.1] - 2026-04-25

### 🐛 Bug Fixes

- Metrics flag



## [0.11.0] - 2026-04-25

### 🐛 Bug Fixes

- Metrics deps



## [0.10.0] - 2026-04-24

### 🚀 Features

- Added http3 feature

### 🐛 Bug Fixes

- Image feature flags
- File names
- Update message derive

### 🚜 Refactor

- Migration numbering
- Db feature flags
- Backend req + middleware
- Endpoints
- Auth feature flags
- Deps order
- Use error report

### ⚙️ Miscellaneous Tasks

- Fix code style issues with clippy
- Added feature test
- Fix code style issues with rustfmt



## [0.9.1] - 2026-04-09

### 🐛 Bug Fixes

- Memory usage



## [0.9.0] - 2026-04-09

### 🐛 Bug Fixes

- Added avatar to detailed user info endpoint



## [0.8.0] - 2026-04-07

### 🚀 Features

- Added option to serve metrics over a different port

### 🐛 Bug Fixes

- Feature flags
- Wrong derive
- Metrics middleware panic
- Metrics extraction

### ⚙️ Miscellaneous Tasks

- Enabled renovate lock file maintenance



## [0.7.0] - 2026-04-05

### 🐛 Bug Fixes

- Rename user info to prevent collision



## [0.6.0] - 2026-04-05

### 🚀 Features

- Added version middleware macro
- Added http proxy
- Added virtual host rewrite and gravatar
- Added db invalid jwt, key and settings table
- Added auth
- Added user and group table
- Added auth handling logic
- Added mail endpoints
- Added settings
- Added setup table
- Added setup endpoints
- Added group endpoints
- Added user endpoints
- Added if not exists to index creation
- Added update message derive macro

### 🐛 Bug Fixes

- Naming
- Wrong item paths
- Better endpoint exposure
- User endpoint pub
- Feature inconsistencies
- Version header location

### 🚜 Refactor

- Use trait for proxy
- Backend file structure

### ⚙️ Miscellaneous Tasks

- Updated deps



## [0.5.0] - 2026-04-04

### 🚀 Features

- Implement operation output for error report
- Added aide derive to db
- Added aide derive to all state
- Added rate limiter
- Added config trait
- Use api router when using openapi
- Better support for other service for run app
- Added openapi json route
- Added swagger docs
- Added config derive macro

### 🐛 Bug Fixes

- Aide trait impl
- Router build lifetime

### ⚙️ Miscellaneous Tasks

- Update aide



## [0.4.13] - 2026-03-15

### 🐛 Bug Fixes

- Errors not working without http feature



## [0.4.12] - 2026-03-04

### 🐛 Bug Fixes

- Impl error report macro not working because of http feature



## [0.4.11] - 2026-02-05

### 🚀 Features

- Added separate serde json features



## [0.4.10] - 2026-02-05

### 🚀 Features

- Only pass log level to logging init

### 🐛 Bug Fixes

- Errors without http status



## [0.4.9] - 2026-01-29

### 🚀 Features

- Added run app with connect info



## [0.4.8] - 2026-01-27

### 🚀 Features

- Added url error impl



## [0.4.7] - 2025-12-06

### 🚀 Features

- Add base router setup
- Added metrics and frontend state init
- Added metrics config



## [0.4.6] - 2025-11-27

### 🐛 Bug Fixes

- Track caller for closures



## [0.4.5] - 2025-11-27

### 🐛 Bug Fixes

- Added missing track caller



## [0.4.4] - 2025-11-03

### 🐛 Bug Fixes

- Updated axum extra



## [0.4.3] - 2025-11-02

### 🚀 Features

- Docker error impl



## [0.4.2] - 2025-10-30

### 🚀 Features

- Impl std error for error report
- Added kube rs error impl



## [0.4.1] - 2025-10-30

### 🚀 Features

- Added state extract method

### 🚜 Refactor

- Replace custom from request derive with official



## [0.4.0] - 2025-10-23

### 🚀 Features

- Added db init
- Added auth utils
- Added health route
- Added new error types
- Added redirect

### 🐛 Bug Fixes

- Webauthn rs error
- Error impl
- Error impl

### 🚜 Refactor

- Moved serde fns



## [0.3.2] - 2025-10-12

### 🚀 Features

- Custom error status
- Added context option for errors without setting status

### 🚜 Refactor

- Log user error only as warning and not error



## [0.3.1] - 2025-10-11

### 🚀 Features

- Added metrics
- Added option for extra labels

### 🐛 Bug Fixes

- Instrument



## [0.3.0] - 2025-10-10

### 🚀 Features

- Added optional filter method for request logging

### 🐛 Bug Fixes

- Correct uri usage in response handler

### 🚜 Refactor

- Removed unnessacary reexports

### 🧪 Testing

- Debug field
- Debug field



## [0.2.4] - 2025-10-09

### 🚀 Features

- Made config figment compatible



## [0.2.3] - 2025-10-07

### 🚀 Features

- New error from



## [0.2.2] - 2025-10-06

### 🐛 Bug Fixes

- Jsonwebtoken



## [0.2.1] - 2025-10-05

### 🚀 Features

- Xml into response



## [0.2.0] - 2025-09-30

### 🚜 Refactor

- Less feature flags



## [0.1.0](https://github.com/Profiidev/centaurus/releases/tag/centaurus-v0.1.0) - 2025-09-28

### Added

- added request utils
- added init code
- initial commit

### Other

- added pipelines
- added missing features
