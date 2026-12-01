
# ConfigurationDetail


## Properties

Name | Type
------------ | -------------
`description` | string
`group_id` | string
`id` | string
`name` | string
`position` | number
`variables` | object

## Example

```typescript
import type { ConfigurationDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "group_id": null,
  "id": null,
  "name": null,
  "position": null,
  "variables": null,
} satisfies ConfigurationDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigurationDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


