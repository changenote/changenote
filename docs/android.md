# Release Android apps with Gradle properties

Use `gradle.properties` instead of a separate `VERSION` file.

## Configure the version source

Set the current release version and build code in `gradle.properties`:

```properties
# Android release metadata
appVersionName=0.10.0
appVersionCode=20
```

These names are a supported project convention, not mandatory Android names.
Your Gradle build must read them and assign them to Android's `versionName`
and `versionCode`.

Adopt an existing source:

```sh
changenote init --name android-app --version-file gradle.properties
```

For a nested app, pass the repository-relative file path, such as `apps/mobile/gradle.properties`.
For an existing [configuration](configuration.md), add the package instead of running `init` again.

## Review the release

```sh
changenote add android-feature --package android-app --bump minor \
  --message "Add an Android feature."
changenote status
```

Check that the plan shows the expected version and tag.
After release approval, follow the [release procedure](releases.md).
For this example, check that the released file has `appVersionName=0.11.0`
and `appVersionCode=21`. Check the code in each app released with a
[fixed group](version-groups.md#fixed-version-groups), even if it had no direct note.

## Supported properties syntax

Use a literal `major.minor.patch` version and a positive decimal code.
Put comments on separate lines: Java properties treat inline comments and
trailing spaces as part of the value.
If the file needs escapes or line continuations, even in unrelated properties,
use a separate version source.

## Code limits and build overrides

For a failed release write, follow [transaction recovery](releases.md#release-write-recovery)
before retrying.

Android's integer range is not Google Play's upload range.
Google Play limits codes to `2100000000` and does not permit reuse.
Select a code above all previously published codes and check the limits of
your distribution channel before publication.

Gradle command-line properties, environment variables, user-level
`gradle.properties`, build variants, and plugins can override the resolved
Android metadata. Verify the version name and code in the built APK.

## Compatibility and rollout

Use a CLI that supports Gradle properties for both release generation and replay.
Do not edit committed release outputs or downgrade a published code to recover a release.

If you synchronize Android, backend, and web versions, configure and test
the full release policy before you replace existing version scripts.
Keep existing release automation unchanged until that migration is authorized.

The local Java properties comparison passed with Temurin JDK 25.0.5+8.

Verify APK builds, signing, device installation, hosted Actions, and store
requirements separately.

## References

- [Android app versioning](https://developer.android.com/studio/publish/versioning)
- [Java Properties syntax](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Properties.html#load(java.io.Reader))
