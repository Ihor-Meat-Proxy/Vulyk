
# UpdateBackupPolicy


## Properties

Name | Type
------------ | -------------
`clear_project` | boolean
`debounce_minutes` | number
`destination_id` | string
`enabled` | boolean
`include_attachments` | boolean
`pack_mode` | string
`project_id` | string
`retain_count` | number
`retain_days` | number
`schedule` | string

## Example

```typescript
import type { UpdateBackupPolicy } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "clear_project": null,
  "debounce_minutes": null,
  "destination_id": null,
  "enabled": null,
  "include_attachments": null,
  "pack_mode": null,
  "project_id": null,
  "retain_count": null,
  "retain_days": null,
  "schedule": null,
} satisfies UpdateBackupPolicy

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateBackupPolicy
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


