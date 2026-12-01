
# RunConfiguration

Run-scoped matrix cell created at CreateRun from a cartesian product of selected library configurations.

## Properties

Name | Type
------------ | -------------
`id` | string
`label` | string
`run_id` | string
`values` | object

## Example

```typescript
import type { RunConfiguration } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "id": null,
  "label": null,
  "run_id": null,
  "values": null,
} satisfies RunConfiguration

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunConfiguration
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


