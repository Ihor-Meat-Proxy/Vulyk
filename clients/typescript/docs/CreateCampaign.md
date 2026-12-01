
# CreateCampaign


## Properties

Name | Type
------------ | -------------
`description` | string
`milestone_id` | string
`name` | string
`parent_id` | string
`sort_order` | number

## Example

```typescript
import type { CreateCampaign } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "milestone_id": null,
  "name": null,
  "parent_id": null,
  "sort_order": null,
} satisfies CreateCampaign

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateCampaign
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


