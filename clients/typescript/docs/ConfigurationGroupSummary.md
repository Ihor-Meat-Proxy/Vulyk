
# ConfigurationGroupSummary


## Properties

Name | Type
------------ | -------------
`description` | string
`id` | string
`name` | string
`position` | number
`project_id` | string
`configuration_count` | number

## Example

```typescript
import type { ConfigurationGroupSummary } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "id": null,
  "name": null,
  "position": null,
  "project_id": null,
  "configuration_count": null,
} satisfies ConfigurationGroupSummary

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigurationGroupSummary
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


