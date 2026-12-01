
# RunConfigurationView


## Properties

Name | Type
------------ | -------------
`id` | string
`label` | string
`run_id` | string
`values` | object
`configuration_ids` | Array&lt;string&gt;

## Example

```typescript
import type { RunConfigurationView } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "id": null,
  "label": null,
  "run_id": null,
  "values": null,
  "configuration_ids": null,
} satisfies RunConfigurationView

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunConfigurationView
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


