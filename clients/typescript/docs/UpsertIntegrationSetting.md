
# UpsertIntegrationSetting


## Properties

Name | Type
------------ | -------------
`config` | object
`enabled` | boolean
`kind` | string
`name` | string
`project_id` | string

## Example

```typescript
import type { UpsertIntegrationSetting } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config": null,
  "enabled": null,
  "kind": null,
  "name": null,
  "project_id": null,
} satisfies UpsertIntegrationSetting

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpsertIntegrationSetting
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


