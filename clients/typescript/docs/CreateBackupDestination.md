
# CreateBackupDestination


## Properties

Name | Type
------------ | -------------
`config` | object
`enabled` | boolean
`kind` | string
`name` | string
`secrets` | object

## Example

```typescript
import type { CreateBackupDestination } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config": null,
  "enabled": null,
  "kind": null,
  "name": null,
  "secrets": null,
} satisfies CreateBackupDestination

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateBackupDestination
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


