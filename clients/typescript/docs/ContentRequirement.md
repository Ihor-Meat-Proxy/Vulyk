
# ContentRequirement


## Properties

Name | Type
------------ | -------------
`acceptance_criteria` | string
`case_keys` | Array&lt;string&gt;
`custom_fields` | [Array&lt;ContentFieldValue&gt;](ContentFieldValue.md)
`description` | string
`external_id` | string
`external_key` | string
`folder_path` | Array&lt;string&gt;
`source` | string
`title` | string
`url` | string

## Example

```typescript
import type { ContentRequirement } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "acceptance_criteria": null,
  "case_keys": null,
  "custom_fields": null,
  "description": null,
  "external_id": null,
  "external_key": null,
  "folder_path": null,
  "source": null,
  "title": null,
  "url": null,
} satisfies ContentRequirement

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ContentRequirement
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


