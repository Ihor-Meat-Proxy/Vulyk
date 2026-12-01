
# UpdateRun


## Properties

Name | Type
------------ | -------------
`description` | string
`external_ref` | string
`finished_at` | Date
`meta` | object
`milestone_id` | string
`name` | string
`started_at` | Date
`status` | string

## Example

```typescript
import type { UpdateRun } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "external_ref": null,
  "finished_at": null,
  "meta": null,
  "milestone_id": null,
  "name": null,
  "started_at": null,
  "status": null,
} satisfies UpdateRun

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateRun
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


