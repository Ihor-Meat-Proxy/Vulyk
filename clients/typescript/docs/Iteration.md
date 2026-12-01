
# Iteration


## Properties

Name | Type
------------ | -------------
`cadence` | string
`campaign_id` | string
`created_at` | Date
`description` | string
`display_id` | string
`id` | string
`mode` | string
`name` | string
`project_id` | string
`reference` | string
`scheduled_end` | Date
`scheduled_start` | Date
`seq_number` | number
`status` | string
`updated_at` | Date

## Example

```typescript
import type { Iteration } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cadence": null,
  "campaign_id": null,
  "created_at": null,
  "description": null,
  "display_id": null,
  "id": null,
  "mode": null,
  "name": null,
  "project_id": null,
  "reference": null,
  "scheduled_end": null,
  "scheduled_start": null,
  "seq_number": null,
  "status": null,
  "updated_at": null,
} satisfies Iteration

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Iteration
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


