
# UpdateMilestone


## Properties

Name | Type
------------ | -------------
`description` | string
`end_date` | Date
`kind` | string
`name` | string
`start_date` | Date
`status` | string

## Example

```typescript
import type { UpdateMilestone } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "end_date": null,
  "kind": null,
  "name": null,
  "start_date": null,
  "status": null,
} satisfies UpdateMilestone

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateMilestone
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


