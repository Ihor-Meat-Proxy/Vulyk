
# BackupRun


## Properties

Name | Type
------------ | -------------
`checksum_sha256` | string
`created_at` | Date
`destination_id` | string
`duration_ms` | number
`error` | string
`finished_at` | Date
`id` | string
`local_path` | string
`policy_id` | string
`project_id` | string
`remote_path` | string
`size_bytes` | number
`started_at` | Date
`status` | string
`summary` | object
`trigger` | string

## Example

```typescript
import type { BackupRun } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "checksum_sha256": null,
  "created_at": null,
  "destination_id": null,
  "duration_ms": null,
  "error": null,
  "finished_at": null,
  "id": null,
  "local_path": null,
  "policy_id": null,
  "project_id": null,
  "remote_path": null,
  "size_bytes": null,
  "started_at": null,
  "status": null,
  "summary": null,
  "trigger": null,
} satisfies BackupRun

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as BackupRun
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


