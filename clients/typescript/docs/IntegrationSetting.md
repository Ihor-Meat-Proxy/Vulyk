
# IntegrationSetting


## Properties

Name | Type
------------ | -------------
`config` | object
`created_at` | Date
`enabled` | boolean
`id` | string
`kind` | string
`name` | string
`project_id` | string
`updated_at` | Date

## Example

```typescript
import type { IntegrationSetting } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config": null,
  "created_at": null,
  "enabled": null,
  "id": null,
  "kind": null,
  "name": null,
  "project_id": null,
  "updated_at": null,
} satisfies IntegrationSetting

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as IntegrationSetting
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


