
# CreateIteration


## Properties

Name | Type
------------ | -------------
`cadence` | string
`case_ids` | Array&lt;string&gt;
`description` | string
`mode` | string
`name` | string
`reference` | string
`scheduled_end` | Date
`scheduled_start` | Date
`status` | string
`suite_ids` | Array&lt;string&gt;

## Example

```typescript
import type { CreateIteration } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cadence": null,
  "case_ids": null,
  "description": null,
  "mode": null,
  "name": null,
  "reference": null,
  "scheduled_end": null,
  "scheduled_start": null,
  "status": null,
  "suite_ids": null,
} satisfies CreateIteration

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateIteration
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


