
# BackupPolicy


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`debounce_minutes` | number
`destination_id` | string
`enabled` | boolean
`id` | string
`include_attachments` | boolean
`last_scheduled_at` | Date
`pack_mode` | string
`project_id` | string
`retain_count` | number
`retain_days` | number
`schedule` | string
`updated_at` | Date

## Example

```typescript
import type { BackupPolicy } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "debounce_minutes": null,
  "destination_id": null,
  "enabled": null,
  "id": null,
  "include_attachments": null,
  "last_scheduled_at": null,
  "pack_mode": null,
  "project_id": null,
  "retain_count": null,
  "retain_days": null,
  "schedule": null,
  "updated_at": null,
} satisfies BackupPolicy

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as BackupPolicy
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


