
# UpdatesStatus


## Properties

Name | Type
------------ | -------------
`active_job` | [UpdateJobPublic](UpdateJobPublic.md)
`capability` | [UpdatesCapability](UpdatesCapability.md)
`check_interval_hours` | number
`current_version` | string
`github_repo` | string
`last_check_error_at` | string
`last_check_error_code` | string
`last_check_error_reset_at` | string
`last_checked_at` | string
`latest_notes` | string
`latest_url` | string
`latest_version` | string
`manual_command` | string
`retention` | [VersionBackupRetention](VersionBackupRetention.md)
`rollback` | [RollbackPointInfo](RollbackPointInfo.md)
`rollback_command` | string
`update_available` | boolean
`version_backups` | [Array&lt;VersionBackupInfo&gt;](VersionBackupInfo.md)

## Example

```typescript
import type { UpdatesStatus } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "active_job": null,
  "capability": null,
  "check_interval_hours": null,
  "current_version": null,
  "github_repo": null,
  "last_check_error_at": null,
  "last_check_error_code": null,
  "last_check_error_reset_at": null,
  "last_checked_at": null,
  "latest_notes": null,
  "latest_url": null,
  "latest_version": null,
  "manual_command": null,
  "retention": null,
  "rollback": null,
  "rollback_command": null,
  "update_available": null,
  "version_backups": null,
} satisfies UpdatesStatus

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdatesStatus
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


